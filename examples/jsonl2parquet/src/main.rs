use std::fs::File;
use std::io;
use std::process::ExitCode;
use std::sync::Arc;

use clap::Parser;

use rs_jsonl2parquet::arrow;
use rs_jsonl2parquet::parquet;

use arrow::datatypes::SchemaRef;
use parquet::arrow::arrow_writer::ArrowWriterOptions;

use rs_jsonl2parquet::conv;

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    schema_filename: String,

    #[arg(short, long)]
    output_parquet_filename: String,

    /// default: no compression
    #[arg(short, long)]
    compression_type: Option<String>,

    #[arg(short, long)]
    compression_level: Option<u8>,

    /// default: no fsync
    #[arg(short, long)]
    fsync_type: Option<String>,
}

type FsyncType = fn(&mut File) -> Result<(), io::Error>;

impl Args {
    fn to_opts(&self) -> Result<ArrowWriterOptions, io::Error> {
        let comp_type = self.compression_type.as_deref().unwrap_or("uncompressed");
        let level = self.compression_level;
        rs_jsonl2parquet::opts::new_simple_opts(comp_type, level)
    }

    fn fsync_fn(&self) -> Result<FsyncType, io::Error> {
        match self.fsync_type.as_deref() {
            None | Some("none") | Some("no") => Ok(conv::fsync_nop),
            Some("all") => Ok(conv::fsync_all),
            Some("data") => Ok(conv::fsync_dat),
            Some(other) => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("unknown fsync type: {}", other),
            )),
        }
    }

    fn stdin2jsonl2parquet2file_with_opts(&self) -> Result<(), io::Error> {
        let schema = rs_jsonl2parquet::schema::filename2schema_default(&self.schema_filename)?;
        let schema_ref: SchemaRef = Arc::new(schema);

        let opts: ArrowWriterOptions = self.to_opts()?;

        let fsync = self.fsync_fn()?;

        conv::stdin2jsonl2parquet2file_with_opts(
            schema_ref,
            opts,
            &self.output_parquet_filename,
            fsync,
        )
    }
}

fn sub() -> Result<(), io::Error> {
    let args = Args::parse();
    args.stdin2jsonl2parquet2file_with_opts()
}

fn main() -> ExitCode {
    match sub() {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
