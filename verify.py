"""Check the packaged app's permission boundary, native ABIs, exports and alignment."""
import os
from pathlib import Path
import platform
import subprocess
import zipfile

os.chdir(Path(__file__).resolve().parent)
sdk = Path(os.environ.get("ANDROID_HOME",Path.home()/"Android/Sdk"))
tools = Path(os.environ.get("BUILD_TOOLS",sdk/"build-tools/36.0.0"))
ndk = Path(os.environ.get("ANDROID_NDK_HOME",sdk/"ndk/28.2.13676358"))
host = {"Linux":"linux-x86_64","Darwin":"darwin-x86_64","Windows":"windows-x86_64"}[platform.system()]
llvm = ndk/"toolchains/llvm/prebuilt"/host/"bin"
exe=".exe" if os.name=="nt" else ""
apk="build/SwipeSort.apk"
def output(*args):
    return subprocess.check_output([str(a) for a in args],text=True)
manifest=output(tools/("aapt2"+exe),"dump","badging",apk)
permission_set={s.split("'")[1] for s in manifest.splitlines() if s.startswith("uses-permission:")}
assert permission_set=={"android.permission."+s for s in ("READ_EXTERNAL_STORAGE","READ_MEDIA_IMAGES","READ_MEDIA_VIDEO","READ_MEDIA_VISUAL_USER_SELECTED")},permission_set
assert "minSdkVersion:'30'" in manifest and "targetSdkVersion:'36'" in manifest
assert "maxSdkVersion='32'" in manifest
with zipfile.ZipFile(apk) as archive:
    assert archive.testzip() is None
    assert {"classes.dex","resources.arsc","AndroidManifest.xml"}.issubset(archive.namelist())
    for abi,arch in [("arm64-v8a","aarch64"),("x86_64","x86_64")]:
        entry=f"lib/{abi}/libswipesort.so"
        path=Path("target")/(arch+"-linux-android")/"release/libswipesort.so"
        assert archive.read(entry)==path.read_bytes()
        assert archive.getinfo(entry).compress_type==zipfile.ZIP_STORED
        symbols=output(llvm/("llvm-nm"+exe),"-D",path)
        for name in ["create","destroy","resume","pause","result","run","onClick","onTouch","onBackPressed"]:
            assert "Java_app_swipesort_local_MainActivity_"+name in symbols,name
        loads=[s for s in output(llvm/("llvm-readelf"+exe),"-lW",path).splitlines() if s.strip().startswith("LOAD ")]
        assert loads and all(int(s.split()[-1],16)>=16384 for s in loads)
        binary=archive.read(entry)
        assert b"createTrashRequest" in binary
        assert b"createDeleteRequest" not in binary
        print(abi,"verified")
print("APK contents, native callbacks, 16 KB ELF alignment and manifest passed.")
