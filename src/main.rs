fn main() {
    println!("Hello, world!");
}

// // /*! ZSTD_compress() :
// //  *  Compresses `src` content as a single zstd compressed frame into already allocated `dst`.
// //  *  NOTE: Providing `dstCapacity >= ZSTD_compressBound(srcSize)` guarantees that zstd will have
// //  *        enough space to successfully compress the data.
// //  *  @return : compressed size written into `dst` (<= `dstCapacity),
// //  *            or an error code if it fails (which can be tested using ZSTD_isError()). */
// // ZSTDLIB_API size_t ZSTD_compress( void* dst, size_t dstCapacity,
// //                             const void* src, size_t srcSize,
// //                                   int compressionLevel);

// // /*! ZSTD_decompress() :
// //  * `compressedSize` : must be the _exact_ size of some number of compressed and/or skippable frames.
// //  *  Multiple compressed frames can be decompressed at once with this method.
// //  *  The result will be the concatenation of all decompressed frames, back to back.
// //  * `dstCapacity` is an upper bound of originalSize to regenerate.
// //  *  First frame's decompressed size can be extracted using ZSTD_getFrameContentSize().
// //  *  If maximum upper bound isn't known, prefer using streaming mode to decompress data.
// //  * @return : the number of bytes decompressed into `dst` (<= `dstCapacity`),
// //  *           or an errorCode if it fails (which can be tested using ZSTD_isError()). */
// // ZSTDLIB_API size_t ZSTD_decompress( void* dst, size_t dstCapacity,
// //                               const void* src, size_t compressedSize);

// /// Returns an error if dst isn't big enough.
// ///
// /// There's a helper function to get an upper bound, so you can allocate your
// /// buffer.
// fn compress(src: &[u8], dst: &mut [u8]) -> Result<usize>;
// fn compress_bound(src_size: usize) -> Result<usize>; // Can fail, but only if src_size is huge (like >2^63 huge).

// /// Similar.
// fn decompress(src: &[u8], dst: &mut [u8]) -> Result<usize>;
// fn get_frame_content_size(src: &[u8]) -> Result<usize>; // Can fail if the header doesn't parse.

// fn usage_example() -> Result<()> {
//     let data = b"abcde";

//     let buf_len = compress_bound(&data)?;
//     let mut compressed = vec![0; buf_len];
//     let len = compress(data, &mut compressed)?;
//     compressed.truncate(len);

//     let buf_len = get_frame_content_size(&compressed)?; // If running this on untrusted input, beware OOM.
//     let mut same_data = vec![0; buf_len];
//     let len = decompress(&compressed, &mut same_data)?;
//     same_data.truncate(len);

//     assert_eq!(data, same_data);

//     Ok(())
// }

// // note: snappy's "simple" API looks like this:
// fn compress(src: &[u8]) -> Vec<u8>; // (which you'd probably impl using the above code examples)
// fn decompress(src: &[u8]) -> Result<Vec<u8>>;
// // and it's "raw" API looks like the above

// /*

// Ok so that looks good to me. What're the tradeoffs with this API?
// * simple, which is nice
// * need whole data in memory before transforming, which isn't always what you want

// Can we re-shape this in terms of Rust std traits?

// (tried but felt stuck)

// TODO first: impl decompression in a highly non-generic way first, and then revisit this.

// */

// ---

/*
OK. Re-visiting this after a little over a week of snappy learning / implementation,
and I feel like I'm starting to get a better handle on things.

Let's write out the current candidate API, and some examples of using it.
*/
mod examples;
