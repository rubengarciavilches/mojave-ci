set -ex
sudo dpkg --add-architecture i386; sudo apt-get update -qq
sudo apt-get install -y -qq wine wine32:i386 xvfb cabextract gcc-mingw-w64-i686 libgl1-mesa-dri:i386 libgl1:i386
curl -sSLo r.exe https://download.microsoft.com/download/8/4/A/84A35BF1-DAFE-4AE8-82AF-AD2AE20B6B14/directx_Jun2010_redist.exe
cabextract -q -F 'JUN2008_d3dx9_38_x86.cab' r.exe; cabextract -q -F d3dx9_38.dll [Jj][Uu][Nn]2008_d3dx9_38_x86.cab
echo "743e77a228e7d75442263ad70051e44534f7972c6326fd34b505a9c2c245894b  d3dx9_38.dll" | sha256sum -c
rustup target add i686-pc-windows-gnu
CARGO_TARGET_I686_PC_WINDOWS_GNU_LINKER=i686-w64-mingw32-gcc cargo build --release --target i686-pc-windows-gnu --manifest-path scripts/d3dx-measure/Cargo.toml
cp $(find scripts/d3dx-measure target -name d3dx-measure.exe | head -1) .
cargo build -p d3dx-tex --example capture
export WINEDEBUG=-all WINEDLLOVERRIDES="d3dx9_38=n;mscoree,mshtml="
mkdir -p out; Xvfb :9 -screen 0 1024x768x24 & sleep 2; export DISPLAY=:9; wineboot -i || true
for s in abgr xbgr; do
  target/debug/examples/capture $s > out/${s}_32bit.tsv 2> out/$s.err || { tail -20 out/$s.err; exit 1; }
  target/debug/examples/capture $s thread > out/${s}_32bit_double.tsv 2>> out/$s.err
done
cat out/*.err
for f in abgr_32bit abgr_32bit_double; do grep -v '^#' crates/d3dx-tex/data/$f.tsv | diff -q - out/$f.tsv && echo "CONTROL $f identical"; done
wc -l out/*.tsv
