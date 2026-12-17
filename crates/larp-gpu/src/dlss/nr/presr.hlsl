// brutalz: DLSS 5 neural rendering before the upscaler ("Pre-SR",
// `crate::dlss::nr::presr`), compiled on demand like the present's passes
// (`cs_5_1`). The picture here is the title's scene in linear light, HDR,
// at its render size, before tone mapping and before the upscaler.
//
// Three passes, all at the upscaler's dispatch, on the title's list:
//
// - measure: one group takes the scene's geometric mean light over a grid
//   of samples and keeps an exposure that lays it at a middle grey, eased
//   from the last frame's (a reset takes it at once);
// - encode: the scene, exposed and pressed into [0, 1) by one hue-keeping
//   scalar on the peak channel (x / sqrt(x^2 + 1)), as the 8-bit,
//   display-encoded "proxy" the model is shown, at its working size;
// - resolve: the model's change, per channel a ratio of light, raised to
//   the strength asked for, laid on the scene at its own size and in its
//   own light (brightening held to `g_max_ratio`), into a copy the
//   upscaler takes in place of the title's colour:
//
//       result = ((scene * e + K) * ((given + K) / (shown + K))^strength - K) / e

cbuffer Params : register(b0) {
    uint g_mode;       // 0 measure, 1 encode, 2 resolve
    uint g_reset;      // measure: take the exposure at once
    uint g_src_w;      // the scene's part of the colour texture (the render size)
    uint g_src_h;
    uint g_work_w;     // the model's working size
    uint g_work_h;
    float g_strength;  // the power each channel's ratio is raised to
    float g_max_ratio; // the most a pixel's light is raised
};

Texture2D<float4> g_src : register(t0);      // the title's colour
Texture2D<float4> g_proxy : register(t1);    // resolve: what the model was shown
Texture2D<float4> g_model : register(t2);    // resolve: what the model gave
Texture2D<float4> g_exposure : register(t3); // measure: the last frame's; else this frame's
RWTexture2D<float4> g_dst : register(u0);    // measure: the exposure; encode: the proxy; resolve: the copy
SamplerState g_linear : register(s0);

static const float3 LUMA = float3(0.2126, 0.7152, 0.0722);
// Where the resolve goes from a change (below) to a ratio (above), in the
// exposed scene's light.
static const float K = 0.05;
// Where the exposure lays the scene's geometric mean.
static const float KEY = 0.18;
// Measure: a grid of 64 x SAMPLE_ROWS samples, a column for each thread.
static const uint SAMPLE_ROWS = 36;
// Measure: the share of the way to this frame's exposure taken each frame.
static const float EASE = 0.05;

groupshared float g_sum[64];

float3 finite_or_zero(float3 v) {
    return float3(isfinite(v.x) ? v.x : 0.0, isfinite(v.y) ? v.y : 0.0, isfinite(v.z) ? v.z : 0.0);
}

float3 srgb_to_linear(float3 v) {
    v = saturate(v);
    return lerp(v / 12.92, pow((v + 0.055) / 1.055, 2.4), step(0.04045, v));
}

float3 linear_to_srgb(float3 v) {
    v = saturate(v);
    return lerp(v * 12.92, 1.055 * pow(max(v, 1e-8), 1.0 / 2.4) - 0.055, step(0.0031308, v));
}

float3 scene(int2 at) {
    int2 q = clamp(at, int2(0, 0), int2((int)g_src_w - 1, (int)g_src_h - 1));
    return max(finite_or_zero(g_src.Load(int3(q, 0)).rgb), 0.0);
}

float exposure() {
    float e = g_exposure.Load(int3(0, 0, 0)).r;
    return isfinite(e) && e > 0.0 ? e : 1.0;
}

float3 to_proxy(float3 lin) {
    float m = max(lin.r, max(lin.g, lin.b));
    return m > 1e-6 ? lin * rsqrt(m * m + 1.0) : lin;
}

void measure_pass(uint gi) {
    float sum = 0.0;
    float x = ((float)gi + 0.5) / 64.0 * (float)g_src_w;
    for (uint j = 0; j < SAMPLE_ROWS; ++j) {
        float y = ((float)j + 0.5) / (float)SAMPLE_ROWS * (float)g_src_h;
        sum += log(max(dot(scene(int2(x, y)), LUMA), 1e-5));
    }
    g_sum[gi] = sum;
    GroupMemoryBarrierWithGroupSync();
    if (gi != 0) {
        return;
    }
    float total = 0.0;
    for (uint i = 0; i < 64; ++i) {
        total += g_sum[i];
    }
    float mean = exp(total / (64.0 * (float)SAMPLE_ROWS));
    float wanted = clamp(KEY / max(mean, 1e-5), 1e-4, 1e5);
    float last = g_exposure.Load(int3(0, 0, 0)).r;
    float e = wanted;
    if (g_reset == 0 && isfinite(last) && last > 0.0) {
        e = exp(lerp(log(last), log(wanted), EASE));
    }
    g_dst[uint2(0, 0)] = float4(e, mean, wanted, 1.0);
}

void encode_pass(uint2 tid) {
    if (tid.x >= g_work_w || tid.y >= g_work_h) {
        return;
    }
    float e = exposure();
    // Four taps across the pixel's footprint in the scene, averaged in the
    // proxy's linear light; at the same size all four are the pixel.
    float2 span = float2((float)g_src_w / (float)g_work_w, (float)g_src_h / (float)g_work_h);
    float2 centre = (float2(tid) + 0.5) * span;
    float3 sum = float3(0.0, 0.0, 0.0);
    [unroll] for (int i = 0; i < 4; ++i) {
        float2 offset = float2((i & 1) != 0 ? 0.25 : -0.25, (i & 2) != 0 ? 0.25 : -0.25) * span;
        sum += to_proxy(scene(int2(floor(centre + offset))) * e);
    }
    g_dst[tid] = float4(linear_to_srgb(sum * 0.25), 1.0);
}

void resolve_pass(uint2 tid) {
    if (tid.x >= g_src_w || tid.y >= g_src_h) {
        return;
    }
    float e = exposure();
    float4 source = g_src.Load(int3(tid, 0));
    float3 before = max(finite_or_zero(source.rgb), 0.0) * e;
    float2 uv = (float2(tid) + 0.5) / float2(g_src_w, g_src_h);
    float3 shown = g_proxy.SampleLevel(g_linear, uv, 0).rgb;
    float3 given = g_model.SampleLevel(g_linear, uv, 0).rgb;
    float3 ratio = (srgb_to_linear(given) + K) / (srgb_to_linear(shown) + K);
    float3 result = (before + K) * pow(max(ratio, 1e-4), max(g_strength, 1.0)) - K;
    // Brightening is held to `g_max_ratio` of the pixel's light (plus a
    // floor): a highlight the proxy pressed down, in a part the model
    // brightened as a whole.
    float was = dot(before, LUMA);
    float now = dot(max(result, 0.0), LUMA);
    float most = was * g_max_ratio + 0.02;
    if (now > most) {
        result *= most / now;
    }
    g_dst[tid] = float4(finite_or_zero(max(result, 0.0) / e), source.a);
}

[numthreads(8, 8, 1)]
void main(uint3 tid : SV_DispatchThreadID, uint gi : SV_GroupIndex) {
    if (g_mode == 0) {
        measure_pass(gi);
    } else if (g_mode == 1) {
        encode_pass(tid.xy);
    } else {
        resolve_pass(tid.xy);
    }
}
