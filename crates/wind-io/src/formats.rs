//! Central catalogue of wind-resource and geospatial formats.
//!
//! `Registered` means a concrete reader/writer is implemented and tested.
//! `Planned` means the format is represented in the architecture but needs
//! a specification, fixture corpus and implementation.

use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FormatFamily {
    WindTimeSeries,
    WindClimate,
    ResourceGrid,
    TerrainAndGis,
    MeteorologicalModel,
    Turbine,
    WindFarmResults,
    Export,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FormatId {
    Wrg, Rsf, Wwr, Wwf,
    Tab, Owc, Omwc, Lib, Gwc, Pwc,
    Map, Bna, Grd, Asc, GeoTiff, Shapefile, GeoJson, GeoPackage,
    NetCdf, Grib, Hdf5,
    Wtg, Pow,
    Csv, Txt, SurferGrd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImplementationStatus {
    Registered,
    Planned,
}

#[derive(Debug, Clone, Copy)]
pub struct FormatInfo {
    pub id: FormatId,
    pub name: &'static str,
    pub family: FormatFamily,
    pub extensions: &'static [&'static str],
    pub can_read: bool,
    pub can_write: bool,
    pub status: ImplementationStatus,
    pub notes: &'static str,
}

pub const FORMAT_CATALOG: &[FormatInfo] = &[
    FormatInfo { id: FormatId::Wrg, name: "WRG", family: FormatFamily::ResourceGrid, extensions: &["wrg"], can_read: true, can_write: false, status: ImplementationStatus::Planned, notes: "Wind resource grid; parser must target a documented WRG variant." },
    FormatInfo { id: FormatId::Rsf, name: "RSF", family: FormatFamily::WindFarmResults, extensions: &["rsf"], can_read: true, can_write: false, status: ImplementationStatus::Planned, notes: "Wind resource/result grid; confirm producer-specific schema." },
    FormatInfo { id: FormatId::Wwr, name: "WWR", family: FormatFamily::WindFarmResults, extensions: &["wwr"], can_read: true, can_write: false, status: ImplementationStatus::Planned, notes: "Wind resource result format; specification required." },
    FormatInfo { id: FormatId::Wwf, name: "WWF", family: FormatFamily::WindFarmResults, extensions: &["wwf"], can_read: true, can_write: false, status: ImplementationStatus::Planned, notes: "Wind field/result format; specification required." },

    FormatInfo { id: FormatId::Tab, name: "TAB", family: FormatFamily::WindClimate, extensions: &["tab"], can_read: true, can_write: false, status: ImplementationStatus::Planned, notes: "Sector-based wind climate table; producer/version may vary." },
    FormatInfo { id: FormatId::Owc, name: "OWC", family: FormatFamily::WindClimate, extensions: &["owc"], can_read: true, can_write: false, status: ImplementationStatus::Planned, notes: "Observed wind climate; confirm exact variant." },
    FormatInfo { id: FormatId::Omwc, name: "OMWC", family: FormatFamily::WindClimate, extensions: &["omwc"], can_read: true, can_write: false, status: ImplementationStatus::Planned, notes: "Observed/processed wind climate; confirm producer schema." },
    FormatInfo { id: FormatId::Lib, name: "LIB", family: FormatFamily::WindClimate, extensions: &["lib"], can_read: true, can_write: false, status: ImplementationStatus::Planned, notes: "Wind climate library; may be a container or application-specific file." },
    FormatInfo { id: FormatId::Gwc, name: "GWC", family: FormatFamily::WindClimate, extensions: &["gwc"], can_read: true, can_write: false, status: ImplementationStatus::Planned, notes: "Generalized wind climate; schema required." },
    FormatInfo { id: FormatId::Pwc, name: "PWC", family: FormatFamily::WindClimate, extensions: &["pwc"], can_read: true, can_write: false, status: ImplementationStatus::Planned, notes: "Predicted wind climate; schema required." },

    FormatInfo { id: FormatId::Map, name: "MAP", family: FormatFamily::TerrainAndGis, extensions: &["map"], can_read: true, can_write: false, status: ImplementationStatus::Planned, notes: "Terrain/roughness map; distinguish application-specific MAP variants." },
    FormatInfo { id: FormatId::Bna, name: "BNA", family: FormatFamily::TerrainAndGis, extensions: &["bna"], can_read: true, can_write: false, status: ImplementationStatus::Planned, notes: "Boundary/geometry exchange." },
    FormatInfo { id: FormatId::Grd, name: "GRD", family: FormatFamily::TerrainAndGis, extensions: &["grd"], can_read: true, can_write: true, status: ImplementationStatus::Planned, notes: "Ambiguous grid extension; detect Surfer ASCII/binary and other variants." },
    FormatInfo { id: FormatId::Asc, name: "ESRI ASCII Grid", family: FormatFamily::TerrainAndGis, extensions: &["asc"], can_read: true, can_write: true, status: ImplementationStatus::Planned, notes: "Raster grid with header and NoData value." },
    FormatInfo { id: FormatId::GeoTiff, name: "GeoTIFF", family: FormatFamily::TerrainAndGis, extensions: &["tif", "tiff"], can_read: true, can_write: true, status: ImplementationStatus::Planned, notes: "Georeferenced raster; CRS and affine transform must be preserved." },
    FormatInfo { id: FormatId::Shapefile, name: "ESRI Shapefile", family: FormatFamily::TerrainAndGis, extensions: &["shp"], can_read: true, can_write: true, status: ImplementationStatus::Planned, notes: "Multi-file dataset: SHP, SHX, DBF and often PRJ." },
    FormatInfo { id: FormatId::GeoJson, name: "GeoJSON", family: FormatFamily::TerrainAndGis, extensions: &["geojson", "json"], can_read: true, can_write: true, status: ImplementationStatus::Planned, notes: "Vector features; JSON extension requires content sniffing." },
    FormatInfo { id: FormatId::GeoPackage, name: "GeoPackage", family: FormatFamily::TerrainAndGis, extensions: &["gpkg"], can_read: true, can_write: true, status: ImplementationStatus::Planned, notes: "SQLite-based geospatial container." },

    FormatInfo { id: FormatId::NetCdf, name: "NetCDF", family: FormatFamily::MeteorologicalModel, extensions: &["nc", "nc4", "cdf"], can_read: true, can_write: true, status: ImplementationStatus::Planned, notes: "Multidimensional scientific data; dimensions, units and calendars matter." },
    FormatInfo { id: FormatId::Grib, name: "GRIB", family: FormatFamily::MeteorologicalModel, extensions: &["grb", "grib", "grb2", "grib2"], can_read: true, can_write: false, status: ImplementationStatus::Planned, notes: "Meteorological binary messages; edition and parameter tables matter." },
    FormatInfo { id: FormatId::Hdf5, name: "HDF5", family: FormatFamily::MeteorologicalModel, extensions: &["h5", "hdf5"], can_read: true, can_write: true, status: ImplementationStatus::Planned, notes: "Hierarchical scientific data; dataset schema is producer-specific." },

    FormatInfo { id: FormatId::Wtg, name: "WTG", family: FormatFamily::Turbine, extensions: &["wtg"], can_read: true, can_write: false, status: ImplementationStatus::Planned, notes: "Wind turbine definition; manufacturer/software variants must be identified." },
    FormatInfo { id: FormatId::Pow, name: "POW", family: FormatFamily::Turbine, extensions: &["pow"], can_read: true, can_write: false, status: ImplementationStatus::Planned, notes: "Power curve/table; verify encoding and column semantics." },

    FormatInfo { id: FormatId::Csv, name: "CSV", family: FormatFamily::WindTimeSeries, extensions: &["csv"], can_read: true, can_write: true, status: ImplementationStatus::Planned, notes: "Generic tabular import/export; schema mapping is configurable." },
    FormatInfo { id: FormatId::Txt, name: "TXT", family: FormatFamily::WindTimeSeries, extensions: &["txt", "dat"], can_read: true, can_write: true, status: ImplementationStatus::Planned, notes: "Delimited/fixed-width text; parser profile required." },
    FormatInfo { id: FormatId::SurferGrd, name: "Surfer GRD", family: FormatFamily::Export, extensions: &["grd"], can_read: true, can_write: true, status: ImplementationStatus::Planned, notes: "Specific GRD dialect; distinguish ASCII DSAA from binary variants." },
];

pub fn by_id(id: FormatId) -> Option<&'static FormatInfo> {
    FORMAT_CATALOG.iter().find(|info| info.id == id)
}

/// Returns all candidates because extensions such as `.grd` are ambiguous.
pub fn detect_by_extension(path: &Path) -> Vec<&'static FormatInfo> {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else { return Vec::new() };
    let ext = ext.to_ascii_lowercase();
    FORMAT_CATALOG.iter()
        .filter(|info| info.extensions.iter().any(|candidate| *candidate == ext))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_detection_is_case_insensitive() {
        let found = detect_by_extension(Path::new("sample.WRG"));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, FormatId::Wrg);
    }

    #[test]
    fn grd_is_reported_as_ambiguous() {
        let found = detect_by_extension(Path::new("terrain.grd"));
        assert!(found.len() >= 2);
    }
}
