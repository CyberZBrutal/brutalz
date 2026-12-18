# VODKA replacement shaders

21 compute and pixel shaders from [VODKA](https://github.com/skuza-oss/vodka) v0.7.7 (GPL-3.0), used in place of brutalz's own translation of the same programs.
The package ships the `.dxil` files in `bin\shader-replace\`, where `shader_replace = auto` finds them. `shader_replace = off` in options.ini goes back to the translated shaders.

- `*.dxil`: unchanged from `shader-replace\` in VODKA's official `vodka-win64.zip` v0.7.7.
- `src/`: their HLSL, unchanged from `shaders/replace/` at VODKA's tag `v0.7.7`. How they are written and compiled: that folder's README.md.

Only programs whose inputs (user data and samplers) are laid out the same in both engines are here. Left out: 52 programs whose inputs differ, 12 ray tracing ones (no fps gain measured), and the ray-tile sorts `a1bf269d5b19f025` and `b1317a69b11072be`, which larp-more-better v0.6.3 fixed natively for black sky bars on RTX 20, 30 and 40.

| Shader | Program |
|---|---|
| `07fb4c723c4241ed.compute` | CS_CombineFacingCountWithNearPlaneContribution_neither |
| `0908c3a85098c08c.compute` | CS_CloudDensityField |
| `136986812880cead.compute` | CS_GatherDensityAreaForReadBack |
| `191ecaed66eea3b1.compute` | CS_ShadowRenderTiledCascades_9945271c_Wrapped |
| `1aa247ed3653b616.compute` | CS_TransmissionVolumetrics_GenerateTiles |
| `2561af9577c47289.compute` | ptfx_CS_lightAtlas_Sprite_7939318e_Wrapped |
| `6871d6e4b3ac9a10.compute` | CS_TransmissionVolumetrics |
| `6f225b641c5b0708.compute` | CS_TransmissionVolumetrics_Tiled_LocalLights |
| `7c1419b5888b6d38.compute` | CS_Gather_Classified_4_255b235d_Wrapped |
| `7c649c422f6208e4.pixel` | (not named in the source) |
| `926c46bab3b86bd6.compute` | CS_TransmissionVolumetricsSubmerged |
| `a10179ab7eda0dc3.compute` | CS_TransmissionVolumetrics_VolumePortalsOnly |
| `a25ed0e3d4d521ba.compute` | CS_ProjectionIteration |
| `b1eb5db361c10621.compute` | (not named in the source) |
| `b8f3f7979d6bbc50.compute` | CS_WriteRasterClassificationResults_71bbdf9d_Wrapped |
| `c07823591d4c66c0.compute` | (not named in the source) |
| `c3f65a5eb6b8cbb3.pixel` | (not named in the source) |
| `d3c330847c597f3c.compute` | CS_ClassifyTilesOptimised_v2 |
| `d72397c79be4bd1a.compute` | CS_CombineFacingCountWithNearPlaneContribution_neither_BoundsCheck |
| `eae3498e6553afa8.compute` | CS_CalcRasterClassificationListCounts |
| `ecbdc68c0c21db6f.compute` | CS_ClassifyTilesOptimised_v2 |
