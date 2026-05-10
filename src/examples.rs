#![allow(dead_code)]

use std::{
    fs::File,
    io::{self, BufRead, Cursor, Read, Write},
};

use anyhow::Result;

fn compress(_input: impl Read, _output: impl Write) -> io::Result<()> {
    todo!()
}

// note: there's a good chance you'd want to split the error values into IO vs corrupt data
fn decompress(_input: impl Read, _output: impl Write) -> Result<()> {
    todo!()
}

struct Decompressor;
impl Decompressor {
    fn new(input: impl Read) -> Self;
    fn uncompressed_len(&mut self) -> Result<usize>; // technically should be u64
    fn decompress(self, out: impl Write) -> Result<()>;
}

// Compression; copy-based use-cases.

fn compress_mem_to_mem(input: &[u8]) -> io::Result<Vec<u8>> {
    let mut out = vec![]; // this uses the simple Write API, but misses pre-allocation (see below)
    compress(input, &mut out)?; // (hoping this elides the extra input buffer...)
    Ok(out)
}

// todo: how to steer users away from using the regular Write API when they want
// a Vec as output?
// * hmm... (maybe alternate API? maybe just thoughtful docs?)
// * maybe we "specialize" the impl so that Vec gets the following behaviour by default?
fn compress_preallocating_output(input: &[u8]) -> io::Result<Vec<u8>> {
    let max_len = input.len(); // max_compressed_len(input.len());
    let mut out = Vec::with_capacity(max_len);
    compress(input, &mut out)?;
    Ok(out)
}

// It's a little clunky, but I think I'm ok with this. It's a use-case that only
// advanced users are likely to care about.
fn compress_into_existing_buffer(input: &[u8], buf: &mut [u8]) -> io::Result<usize> {
    // (where the user checks buf.len() against max_compressed_len before calling us)
    let mut cursor = Cursor::new(buf);
    compress(input, &mut cursor)?;
    let len = usize::try_from(cursor.position()).unwrap();
    Ok(len)
}

fn compress_file_to_mem(file: File) -> io::Result<Vec<u8>> {
    let len = usize::try_from(file.metadata()?.len())
        .map_err(|len| io::Error::other(format!("file size larger than address space: {}", len)))?;

    let mut out = Vec::with_capacity(len); // Vec::with_capacity(max_compressed_len(len));
    compress(file, &mut out)?;
    Ok(out)
}

// (file-to-file is similar)
fn compress_mem_to_file(input: &[u8], file: &mut File) -> io::Result<()> {
    compress(input, file)?;
    Ok(())
}

// Decompression, copy-based use-cases.

fn decompress_mem_to_mem(compressed: &[u8]) -> Result<Vec<u8>> {
    let mut decompressed = vec![]; // (missing preallocation; see below)
    decompress(compressed, &mut decompressed)?; // (hoping this elides the extra output buffer...)
    Ok(decompressed)
}

// I guess we'd include docs explaining why there's two APIs
fn decompress_preallocating_output(compressed: &[u8]) -> Result<Vec<u8>> {
    let mut de = Decompressor::new(compressed); // (only has the below 2 fxns, for now)
    let len = de.uncompressed_len()?;
    let mut out = Vec::with_capacity(len);
    // io::copy(de, &mut out); // (this would probably introduce extra buffers ((elision??)))
    de.decompress(&mut out)?;
    Ok(out)
}

// file-to-mem -- exact same as above
// mem-to-file -- even simpler; same as compress

// --- Ok. now what about "wrapper"-style APIs?

fn decompress_wrapper(input: impl Read) -> impl BufRead {
    Decompressor::new(input)

    // ideally if the user is gonna read_to_end, they also use the .uncompressed_len()
    // API to preallocate
}

fn decompress_alt_wrapper(output: impl Write) -> impl Write {
    Decompressor::new(output)

    // !
    // much harder to use with preallocation, I think:
    // * you can't call uncomp_len() until some number of bytes have been pushed in
    // * which requires you to have already wrapped the output sink, so you can't now point
    //   it at a fresh allocation
}

fn compress_wrapper(output: impl Write) -> impl Write {
    Compressor::new(output)

    // (the user may preallocate with max_compressed_len before they pass in the output sink)
    // It's less clear that the input buffer can be elided in the slice case...
    // * but an experiment is the way to go either way! (todo)
}

fn compress_alt_wrapper(input: impl Read) -> impl BufRead {
    Compressor::new(input)

    // (user can preallocate as normal)
    // unclear re: eliding input buffer, but maybe (-- experiment!)
    // we're definitely holding an output buffer as well (doubtful io::copy elides, but maybe!)
}

// Q: how to relate these to the other APIs in terms of impls?
// * can one be written as a wrapper around the other?

// Since the copy-like API is an all-at-once copy, we can't reuse it as the basis for the others.

fn compress_copy_api(input: impl Read, output: impl Write) -> io::Result<()> {
    let mut output = compress_wrapper(output);

    let mut buf = vec![0; 64 * 1024];
    loop {
        let len = input.read(buf)?;
        output.write_all(&buf[..len])?;
    }

    // or something
    // (could also use io copy -- idk how the perf would compare)
}

fn decompress_copy_api(input: impl Read, output: impl Write) -> Result<()> {
    let mut input = decompress_wrapper(input);

    let mut buf = vec![0; 64 * 1024];
    loop {
        input.read_exact(buf)?;
        output.write_all(buf)?;
    }

    // or something
    // (could also use io copy -- idk how the perf would compare)
}
