"""Cross-platform APK packager. Run with Python 3.10+, Rust, JDK 17+ and Android SDK."""
from pathlib import Path
import os, platform, subprocess, zipfile, sys
os.chdir(Path(__file__).resolve().parent)
env = os.environ.copy()
win = os.name == "nt"
sdk = Path(env.get("ANDROID_HOME", Path.home() / "Android/Sdk"))
tools = Path(env.get("BUILD_TOOLS", sdk / "build-tools/36.0.0"))
api = Path(env.get("ANDROID_JAR", sdk / "platforms/android-36/android.jar"))
ndk = Path(env.get("ANDROID_NDK_HOME",sdk / "ndk/28.2.13676358"))
host = {"Linux":"linux-x86_64","Darwin":"darwin-x86_64","Windows":"windows-x86_64"}[platform.system()]
llvm = ndk/"toolchains/llvm/prebuilt"/host/"bin"
out = Path("build")
out.mkdir(exist_ok=True)
def tool(name):
    return tools / (name + ((".bat" if name in ("d8","apksigner") else ".exe") if win else ""))
def run(*args):
    subprocess.run(list(map(str,args)), env=env, check=True)
for path in [api,llvm,tool("aapt2")]:
    if not path.exists(): sys.exit(f"Missing Android component at {path}. See README.md.")
abis = {"arm64-v8a":"aarch64-linux-android","x86_64":"x86_64-linux-android"}
for triple in abis.values():
    target="CARGO_TARGET_"+triple.replace("-","_").upper()
    env[target+"_LINKER"]=str(llvm/(triple+"30-clang"+(".cmd" if win else "")))
    env[target+"_RUSTFLAGS"]="-C link-arg=-Wl,-z,max-page-size=16384"
run("cargo","build","--locked","--release",*[v for triple in abis.values() for v in ("--target",triple)])
exe = out / ("bridge.exe" if win else "bridge")
bridge = out/"MainActivity.class"
run("rustc","--edition=2021","tools/bridge.rs","-o",exe)
run(exe,bridge)
run(tool("d8"),"--lib",api,"--min-api","30","--output",out,bridge)
run(tool("aapt2"),"compile","--dir","res","-o",out/"resources.zip")
raw=out/"unsigned.apk"
run(tool("aapt2"),"link","-I",api,"--manifest","AndroidManifest.xml","-o",raw,out/"resources.zip")
with zipfile.ZipFile(raw,"a",compression=zipfile.ZIP_STORED) as z:
    z.write(out/"classes.dex","classes.dex")
    for abi,triple in abis.items():
        z.write(Path("target")/triple/"release/libswipesort.so",f"lib/{abi}/libswipesort.so")
aligned=out/"aligned.apk"
run(tool("zipalign"),"-f","-P","16","4",raw,aligned)
key=Path.home()/".android"/"swipesort-test.jks"
key.parent.mkdir(exist_ok=True)
if not key.exists():
    run("keytool","-genkeypair","-alias","swipesort","-keystore",key,"-keyalg","RSA","-keysize","2048","-validity","3650","-dname","CN=SwipeSort Local Test","-storepass","android","-keypass","android")
apk=out/"SwipeSort.apk"
run(tool("apksigner"),"sign","--ks",key,"--ks-pass","pass:android","--ks-key-alias","swipesort","--out",apk,aligned)
run(tool("apksigner"),"verify","--verbose",apk)
run(tool("zipalign"),"-c","-P","16","4",apk)
print(apk.resolve())
