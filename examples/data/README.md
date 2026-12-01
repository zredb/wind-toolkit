# Example data policy

Only source files whose provenance can be stated are stored as sample fixtures.
No synthetic wind-resource files are presented as real-world samples.

## Included files

- `wrg/规则排布测试-甲子_map_S1_Mapping_powerdensity.wrg`
- `wrg/yhf_sslw_test_DefaultSimulation (2)_map_S1_Mapping(1)_80m_powerdensity.wrg`

Both files were supplied by the project owner in the ChatGPT conversation and are copied byte-for-byte. Their original filenames are preserved. They are suitable for local parser and visualization development. The package does not assert that they may be redistributed publicly; confirm the owner's rights and any project confidentiality requirements before publishing them.

See `../../docs/sample-data-manifest.json` for dimensions, record counts, byte sizes and SHA-256 checksums.

## Formats not included

There are currently no verified native fixture files in this package for TAB, OWC, OMWC, LIB, GWC, PWC, RSF, WWR, WWF, MAP, BNA, GRD, ASC, GeoTIFF, SHP, GeoJSON, GPKG, NetCDF, GRIB, HDF5, WTG or POW. Do not create placeholder files with these extensions and call them samples. Add fixtures only when an authentic source file and its producer/version/license are known.

Official public dataset documentation that can be used to obtain additional real data:

- NLR WIND Toolkit CSV download/API: <https://developer.nlr.gov/docs/wind/wind-toolkit/wtk-download/>
- NLR WIND Toolkit SAM/SRW download/API: <https://developer.nlr.gov/docs/wind/wind-toolkit/wtk-srw-download/>
- Copernicus ERA5 time-series dataset (NetCDF or CSV; account/terms apply): <https://cds.climate.copernicus.eu/datasets/reanalysis-era5-single-levels-timeseries>

These are source references, not bundled files. API-generated or account-gated files must be downloaded from the provider and then added with their provenance and license metadata.
