# Portable Windows release

Run `package-portable.ps1` from PowerShell to build and create the Windows x64 portable ZIP. The script runs `cargo tauri build --no-bundle`, then stages the executable, ONNX Runtime DLL, optional x64 WebView2 loader, bundled resources, license notices, and README next to one another. The app resolves `resources/` relative to its executable before trying Tauri's managed resource paths.

The complete `espeak-ng-data/` tree is retained by default. To optionally trim roughly 15 MB from the ZIP, remove unused language dictionaries while retaining at least `en_dict`, `my_dict`, `phondata*`, `phonindex`, `phontab`, `intonations`, `lang/gmw/en*`, `lang/sit/my`, and `voices/`. Check the resulting English and Burmese phonemization before distributing a trimmed build.
