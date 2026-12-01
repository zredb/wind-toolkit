# WRG heatmap example

Use the authentic WRG files in `../data/wrg/` as parser and renderer fixtures:

- `规则排布测试-甲子_map_S1_Mapping_powerdensity.wrg` (204 x 239 declared grid; 48,756 GridPoint records)
- `yhf_sslw_test_DefaultSimulation (2)_map_S1_Mapping(1)_80m_powerdensity.wrg` (221 x 176 declared grid; 38,896 GridPoint records)

Both files are owner-supplied inputs, not synthetic examples. Check `docs/sample-data-manifest.json` for hashes and provenance. The current workspace skeleton does not yet implement a WRG parser or GPU heatmap pipeline; these fixtures are provided for that implementation work.
