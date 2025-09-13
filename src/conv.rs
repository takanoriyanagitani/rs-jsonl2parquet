use std::fs::File;
use std::io;
use std::path::Path;

use io::BufRead;
use io::Write;

use arrow::datatypes::SchemaRef;
use arrow::record_batch::RecordBatch;

use parquet::arrow::ArrowWriter;
use parquet::arrow::arrow_writer::ArrowWriterOptions;

pub fn schema2jsonl2iter<R>(
    sch: SchemaRef,
    jsonl: R,
) -> Result<impl Iterator<Item = Result<RecordBatch, io::Error>>, io::Error>
where
    R: BufRead,
{
    let rbld = arrow::json::ReaderBuilder::new(sch);
    let rdr = rbld.build(jsonl).map_err(io::Error::other)?;
    Ok(rdr.map(|rbat| rbat.map_err(io::Error::other)))
}

pub fn iter2parquet<I, W>(jsonl: I, mut wtr: ArrowWriter<W>) -> Result<W, io::Error>
where
    I: Iterator<Item = Result<RecordBatch, io::Error>>,
    W: Write + Send,
{
    for rbat in jsonl {
        let bat: RecordBatch = rbat?;
        wtr.write(&bat)?;
    }
    wtr.into_inner().map_err(io::Error::other)
}

pub fn jsonl2parquet_with_opts<R, W>(
    sch: SchemaRef,
    jsonl: R,
    opts: ArrowWriterOptions,
    wtr: W,
) -> Result<(), io::Error>
where
    R: BufRead,
    W: Write + Send,
{
    let bit = schema2jsonl2iter(sch.clone(), jsonl)?;
    let awtr = ArrowWriter::try_new_with_options(wtr, sch, opts)?;
    let mut w: W = iter2parquet(bit, awtr)?;
    w.flush()
}

pub fn fsync_nop(_: &mut File) -> Result<(), io::Error> {
    Ok(())
}

pub fn fsync_all(f: &mut File) -> Result<(), io::Error> {
    f.sync_all()
}

pub fn fsync_dat(f: &mut File) -> Result<(), io::Error> {
    f.sync_data()
}

pub fn stdin2jsonl2parquet2file_with_opts<P, F>(
    sch: SchemaRef,
    opts: ArrowWriterOptions,
    filename: P,
    fsync: F,
) -> Result<(), io::Error>
where
    P: AsRef<Path>,
    F: Fn(&mut File) -> Result<(), io::Error>,
{
    let jsonl = io::stdin().lock();
    let mut f = File::create(filename)?;

    jsonl2parquet_with_opts(sch, jsonl, opts, &mut f)?;

    f.flush()?;
    fsync(&mut f)
}
