use std::io;

use parquet::basic::Compression;
use parquet::basic::GzipLevel;
use parquet::basic::ZstdLevel;

use parquet::file::properties::WriterProperties;

use parquet::arrow::arrow_writer::ArrowWriterOptions;

#[derive(Debug)]
pub enum BasicCompression {
    Uncompressed,
    Snappy,
    Gzip(u8),
    Lzo,
    Lz4,
    Zstd(u8),
}

impl std::str::FromStr for BasicCompression {
    type Err = io::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        BasicCompression::from_str_with_level(s, None)
    }
}

impl BasicCompression {
    pub fn with_level(self, level: u8) -> Self {
        match self {
            BasicCompression::Gzip(_) => BasicCompression::Gzip(level),
            BasicCompression::Zstd(_) => BasicCompression::Zstd(level),
            _ => self,
        }
    }
}

impl BasicCompression {
    pub fn from_str_with_level(s: &str, level: Option<u8>) -> Result<Self, io::Error> {
        match s.to_ascii_lowercase().as_str() {
            "uncompressed" => Ok(Self::Uncompressed),
            "snappy" => Ok(Self::Snappy),

            "lzo" => Ok(Self::Lzo),
            "lz4" => Ok(Self::Lz4),

            "gzip" => Ok(level.map(Self::Gzip).unwrap_or(Self::gzip_default())),
            "gzip_default" => Ok(Self::gzip_default()),
            "gzip_fast" => Ok(Self::gzip_fast()),
            "gzip_best" => Ok(Self::gzip_best()),

            "zstd" => Ok(level.map(Self::Zstd).unwrap_or(Self::zstd_default())),
            "zstd_default" => Ok(Self::zstd_default()),
            "zstd_fast" => Ok(Self::zstd_fast()),
            "zstd_better" => Ok(Self::zstd_better()),
            "zstd_best" => Ok(Self::zstd_best()),

            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("unknown compression type: {}", s),
            )),
        }
    }
}

impl Default for BasicCompression {
    fn default() -> Self {
        Self::Uncompressed
    }
}

impl BasicCompression {
    pub fn gzip_fast() -> Self {
        Self::Gzip(1)
    }

    pub fn gzip_default() -> Self {
        Self::Gzip(6)
    }

    pub fn gzip_best() -> Self {
        Self::Gzip(9)
    }

    pub fn zstd_fast() -> Self {
        Self::Zstd(1)
    }

    pub fn zstd_default() -> Self {
        Self::Zstd(3)
    }

    pub fn zstd_better() -> Self {
        Self::Zstd(7)
    }

    pub fn zstd_best() -> Self {
        Self::Zstd(11)
    }
}

pub fn gzlevel2comp(l: u8) -> Result<Compression, io::Error> {
    let gl = GzipLevel::try_new(l.into()).map_err(io::Error::other)?;
    Ok(Compression::GZIP(gl))
}

pub fn zlevel2comp(l: u8) -> Result<Compression, io::Error> {
    let zl = ZstdLevel::try_new(l.into()).map_err(io::Error::other)?;
    Ok(Compression::ZSTD(zl))
}

impl TryFrom<BasicCompression> for Compression {
    type Error = io::Error;
    fn try_from(b: BasicCompression) -> Result<Self, Self::Error> {
        match b {
            BasicCompression::Uncompressed => Ok(Compression::UNCOMPRESSED),
            BasicCompression::Snappy => Ok(Compression::SNAPPY),
            BasicCompression::Gzip(l) => gzlevel2comp(l),
            BasicCompression::Lzo => Ok(Compression::LZO),
            BasicCompression::Lz4 => Ok(Compression::LZ4),
            BasicCompression::Zstd(l) => zlevel2comp(l),
        }
    }
}

impl TryFrom<BasicCompression> for WriterProperties {
    type Error = io::Error;
    fn try_from(b: BasicCompression) -> Result<Self, Self::Error> {
        let c: Compression = b.try_into()?;
        Ok(WriterProperties::builder().set_compression(c).build())
    }
}

impl TryFrom<BasicCompression> for ArrowWriterOptions {
    type Error = io::Error;
    fn try_from(b: BasicCompression) -> Result<Self, Self::Error> {
        let p: WriterProperties = b.try_into()?;
        Ok(ArrowWriterOptions::new().with_properties(p))
    }
}

pub fn new_simple_opts(
    compression_type: &str,
    compression_level: Option<u8>,
) -> Result<ArrowWriterOptions, io::Error> {
    let basic_compression =
        BasicCompression::from_str_with_level(compression_type, compression_level)?;
    let opts: ArrowWriterOptions = basic_compression.try_into()?;
    Ok(opts)
}
