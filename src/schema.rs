use std::fs::File;
use std::io;
use std::path::Path;

use io::Read;

use arrow::datatypes::DataType;
use arrow::datatypes::Field;
use arrow::datatypes::Schema;
use arrow::datatypes::TimeUnit;

use serde::Deserialize;
use serde::Serialize;

#[derive(Debug, PartialEq, Eq, Clone, Copy, Deserialize, Serialize)]
pub enum BasicType {
    Boolean,
    String,
    Integer,
    Float,
    Date,
    Timestamp,
}

impl From<BasicType> for DataType {
    fn from(b: BasicType) -> Self {
        match b {
            BasicType::Boolean => DataType::Boolean,
            BasicType::String => DataType::Utf8,
            BasicType::Integer => DataType::Int64,
            BasicType::Float => DataType::Float64,
            BasicType::Date => DataType::Date32,
            BasicType::Timestamp => DataType::Timestamp(TimeUnit::Microsecond, None),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Deserialize, Serialize)]
pub struct BasicField {
    pub name: String,
    pub dtyp: BasicType,
    pub null: bool,
}

impl From<BasicField> for Field {
    fn from(b: BasicField) -> Self {
        Field::new(&b.name, DataType::from(b.dtyp), b.null)
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Deserialize, Serialize)]
pub struct BasicSchema {
    pub fields: Vec<BasicField>,
}

impl From<BasicSchema> for Schema {
    fn from(b: BasicSchema) -> Self {
        let fields: Vec<Field> = b.fields.into_iter().map(Field::from).collect();
        Schema::new(fields)
    }
}

pub fn slice2basic_schema(s: &[u8]) -> Result<BasicSchema, io::Error> {
    serde_json::from_slice(s).map_err(io::Error::other)
}

pub fn slice2schema(s: &[u8]) -> Result<Schema, io::Error> {
    slice2basic_schema(s).map(|b| b.into())
}

pub fn reader2schema<R>(rdr: R, max_size: u64) -> Result<Schema, io::Error>
where
    R: Read,
{
    let mut taken = rdr.take(max_size);
    let mut buf: Vec<u8> = vec![];
    taken.read_to_end(&mut buf)?;
    slice2schema(&buf)
}

pub const SCHEMA_SIZE_MAX_DEFAULT: u64 = 1048576;

pub fn filename2schema<P>(filename: P, max_size: u64) -> Result<Schema, io::Error>
where
    P: AsRef<Path> + std::fmt::Debug,
{
    let f: File = File::open(&filename)
        .map_err(|e| format!("unable to open the schema {filename:#?}: {e}"))
        .map_err(io::Error::other)?;
    reader2schema(f, max_size)
}

pub fn filename2schema_default<P>(filename: P) -> Result<Schema, io::Error>
where
    P: AsRef<Path> + std::fmt::Debug,
{
    filename2schema(filename, SCHEMA_SIZE_MAX_DEFAULT)
}
