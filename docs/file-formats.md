# Wind Toolkit file-format support matrix

The catalogue describes candidate formats, not a claim that every parser is implemented. A format can have a real fixture without having a parser, and a format can be listed without having a fixture.

| Family | Formats | Purpose | Fixture in this package |
|---|---|---|---|
| Wind time series | CSV, TXT/DAT | Mast, met station, SCADA, LiDAR/SoDAR-derived time series | No native fixture; provider documentation links only |
| Wind climate | TAB, OWC, OMWC, LIB, GWC, PWC | Sector frequency, Weibull parameters, wind climate summaries | None verified |
| Resource grids/results | WRG, RSF, WWR, WWF | Spatial wind resource fields and application result grids | WRG: 2 owner-supplied real files |
| Terrain/GIS | MAP, BNA, GRD, ASC, GeoTIFF, SHP, GeoJSON, GPKG | Terrain, roughness, boundaries, raster/vector layers | None verified |
| Meteorological models | NetCDF, GRIB, HDF5 | ERA5, MERRA-2, WRF and other multidimensional model products | None bundled; ERA5 provider supports NetCDF/CSV delivery |
| Turbine | WTG, POW, CSV | Turbine metadata, power curve and thrust-coefficient curve | None verified |
| Export | CSV, TXT, GeoTIFF, NetCDF, GeoPackage, Surfer GRD | Interchange and analysis results | No native fixture bundled |

## Included real fixtures

See [`sample-data-manifest.json`](sample-data-manifest.json) and [`../examples/data/README.md`](../examples/data/README.md). The two WRG fixtures are copied byte-for-byte from files supplied by the project owner. Their header dimensions and GridPoint record counts were checked, and SHA-256 hashes are recorded.

## Authoritative external sample sources (not bundled)

- NLR WIND Toolkit CSV API: <https://developer.nlr.gov/docs/wind/wind-toolkit/wtk-download/>. Documentation includes CSV schema and example output; a provider-generated CSV file is not included.
- NLR WIND Toolkit SAM/SRW API: <https://developer.nlr.gov/docs/wind/wind-toolkit/wtk-srw-download/>. Documentation includes an SRW example; a provider-generated SRW file is not included.
- Copernicus ERA5 time-series dataset: <https://cds.climate.copernicus.eu/datasets/reanalysis-era5-single-levels-timeseries>. The provider offers NetCDF and CSV downloads; download requires using the service and accepting its terms.

## Important format caveats

- Extensions are hints, not proof. Probe file signatures/headers and validate schemas.
- `.grd` is ambiguous: Surfer ASCII/binary and other grid formats must be distinguished.
- `.map`, `.tab`, `.lib`, `.owc`, `.omwc`, `.gwc`, `.pwc`, `.rsf`, `.wwr`, `.wwf`, `.wtg` and `.pow` can be producer- or version-specific. Maintain separate reader implementations/profiles when specifications differ. Do not create placeholder files with these extensions.
- Shapefile is a sidecar-file set, not a standalone `.shp` file.
- NetCDF/HDF5 are containers; variable names, dimensions, units, calendars and CRS must be mapped through import profiles.
- GRIB decoding requires edition-aware metadata and parameter tables.
- LiDAR/SoDAR are data acquisition technologies, not one universal file format. Their exports should initially enter through configurable CSV/TXT import profiles; add vendor-specific readers only when authentic vendor samples are available.

## Reader implementation policy

1. Add one fixture directory per format and producer/version.
2. Record source URL or owner-provided provenance, license/redistribution terms, producer/version, and checksum.
3. Implement content probing and parser validation.
4. Normalize into domain models (`WindTimeSeries`, `WindClimate`, `WindField`, `TurbineDefinition`, or an explicitly typed external dataset).
5. Preserve source metadata, CRS, units, height, timestamp/calendar and NoData rules.
6. Add round-trip tests for writable formats.
