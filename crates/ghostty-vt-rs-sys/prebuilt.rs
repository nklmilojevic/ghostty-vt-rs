// Written by .github/workflows/prebuilt.yml from the release `ghostty-<commit12>`: the Ghostty
// commit the archives were built from, and the SHA-256 of each target's archive. A commit other
// than build.rs's GHOSTTY_COMMIT means no prebuilt library for any target.
const PREBUILT_COMMIT: &str = "58deb5fb92503433c9da25047f9e7932b0ef1a2c";
const PREBUILT: &[(&str, &str)] = &[
    ("aarch64-apple-darwin", "5c5e0101a60bdedf3ec7ec331fd23da91e6276901aa16f56fd65f20ebc1b358b"),
    ("aarch64-apple-ios-sim", "def517a5010747d7c0a01d00ccd0746430d084dd48390d09de02862770b24f67"),
    ("aarch64-apple-ios", "1e9c59eee2671e394161184948a0c07969aa0aa8f9991e9f1b0d71662483b953"),
    ("aarch64-unknown-linux-gnu", "4662d08fee92b85f86a95879c67794e16798ec0f68b0c28653a49b22c2dbe28c"),
    ("aarch64-unknown-linux-musl", "ade6978f3cec6c337134c37e5162f8894a6ddffbca48f768e128fd2fb53c761c"),
    ("wasm32-unknown-unknown", "385c7946ca1167373c65565c9024a29bde576043081aab7707d00ca781effd81"),
    ("x86_64-unknown-linux-gnu", "70ecd3fe163fc0c93d77cbf5de44cf787128c0f41e055551f96b3fcd32691678"),
    ("x86_64-unknown-linux-musl", "416e374e591bef73025596f50d266daee8eb10afb6b5e9e792fb3f1512680aaf"),
];
