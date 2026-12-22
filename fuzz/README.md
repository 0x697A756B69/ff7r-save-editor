# Fuzzing

Targets: `parse` (arbitrary bytes into the parser), `edit` (structured edits and
corruptions of a synthetic slot) and `edit_ops` (add/remove/set through the edit modules).
Needs the nightly toolchain and cargo-fuzz.

On Windows the AddressSanitizer DLL must be on `PATH`:

    $env:PATH = "$env:USERPROFILE\.cargo\bin;C:\Program Files\Microsoft Visual Studio\18\Community\VC\Tools\MSVC\14.52.37025\bin\Hostx64\x64;$env:PATH"
    cd fuzz
    cargo +nightly fuzz run parse corpus/parse seeds/parse -- -max_total_time=60
    cargo +nightly fuzz run edit  corpus/edit  seeds/edit  -- -max_total_time=60
    cargo +nightly fuzz run edit_ops corpus/edit_ops seeds/edit_ops -- -max_total_time=60

`edit` builds and parses the ~9 MB fixture once and clones it per run. The library
re-parses the whole image on each edit (~90 ms with sanitizer instrumentation), so
expect about 10 runs/s per process; add `-jobs=N -workers=N` to use several cores.

Corpus and artifacts are git-ignored. Seeds must stay synthetic: never commit a real save.
