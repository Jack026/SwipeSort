// Generates a single JVM class with no app logic: Android lifecycle -> Rust JNI.
// A class is needed for framework callbacks such as onActivityResult.
use std::{env, fs};
const ACT: &str = "app/swipesort/local/MainActivity";
const BASE: &str = "android/app/Activity";
fn u(buf: &mut Vec<u8>, n: u16) {
    buf.extend(n.to_be_bytes());
}
#[derive(Default)]
struct Pool {
    entries: Vec<Vec<u8>>,
}
impl Pool {
    fn add(&mut self, b: Vec<u8>) -> u16 {
        if let Some(i) = self.entries.iter().position(|x| *x == b) {
            return (i + 1) as u16;
        }
        self.entries.push(b);
        self.entries.len() as u16
    }
    fn utf(&mut self, s: &str) -> u16 {
        let mut b = vec![1];
        u(&mut b, s.len() as u16);
        b.extend(s.as_bytes());
        self.add(b)
    }
    fn reference(&mut self, tag: u8, n: u16) -> u16 {
        let mut b = vec![tag];
        u(&mut b, n);
        self.add(b)
    }
    fn class(&mut self, s: &str) -> u16 {
        let n = self.utf(s);
        self.reference(7, n)
    }
    fn method(&mut self, c: &str, m: &str, sig: &str) -> u16 {
        let ci = self.class(c);
        let mut nt = vec![12];
        u(&mut nt, self.utf(m));
        u(&mut nt, self.utf(sig));
        let mut b = vec![10];
        u(&mut b, ci);
        u(&mut b, self.add(nt));
        self.add(b)
    }
    fn decl(&mut self, name: &str, sig: &str, flags: u16, code: &[u8]) -> Vec<u8> {
        let mut b = vec![];
        u(&mut b, flags);
        u(&mut b, self.utf(name));
        u(&mut b, self.utf(sig));
        u(&mut b, if code.is_empty() { 0 } else { 1 });
        if !code.is_empty() {
            u(&mut b, self.utf("Code"));
            b.extend((12 + code.len() as u32).to_be_bytes());
            u(&mut b, 6);
            u(&mut b, 6);
            b.extend((code.len() as u32).to_be_bytes());
            b.extend(code);
            u(&mut b, 0);
            u(&mut b, 0);
        }
        b
    }
}
fn main() {
    let mut p = Pool::default();
    let mut body = vec![];
    u(&mut body, 0x31);
    u(&mut body, p.class(ACT));
    u(&mut body, p.class(BASE));
    u(&mut body, 3);
    for c in [
        "android/view/View$OnClickListener",
        "android/view/View$OnTouchListener",
        "java/lang/Runnable",
    ] {
        u(&mut body, p.class(c))
    }
    let mut methods = vec![];
    let lib = p.utf("swipesort");
    let mut init = vec![0x13];
    u(&mut init, p.reference(8, lib));
    init.push(0xb8);
    u(
        &mut init,
        p.method("java/lang/System", "loadLibrary", "(Ljava/lang/String;)V"),
    );
    init.push(0xb1);
    methods.push(p.decl("<clinit>", "()V", 8, &init));
    for (name, sig, hook, args) in [
        ("<init>", "()V", "", &[0x2a][..]),
        (
            "onCreate",
            "(Landroid/os/Bundle;)V",
            "create",
            &[0x2a, 0x2b],
        ),
        ("onResume", "()V", "resume", &[0x2a]),
        ("onPause", "()V", "pause", &[0x2a]),
        ("onDestroy", "()V", "destroy", &[0x2a]),
        (
            "onActivityResult",
            "(IILandroid/content/Intent;)V",
            "result",
            &[0x2a, 0x1b, 0x1c, 0x2d],
        ),
    ] {
        let mut code = args.to_vec();
        code.push(0xb7);
        u(&mut code, p.method(BASE, name, sig));
        if !hook.is_empty() {
            methods.push(p.decl(hook, sig, 0x102, &[]));
            code.extend(args);
            code.push(0xb7);
            u(&mut code, p.method(ACT, hook, sig));
        }
        code.push(0xb1);
        methods.push(p.decl(name, sig, 1, &code));
    }
    for (name, sig) in [
        ("onClick", "(Landroid/view/View;)V"),
        (
            "onTouch",
            "(Landroid/view/View;Landroid/view/MotionEvent;)Z",
        ),
        ("run", "()V"),
        ("onBackPressed", "()V"),
    ] {
        methods.push(p.decl(name, sig, 0x101, &[]))
    }
    u(&mut body, 0);
    u(&mut body, methods.len() as u16);
    for m in methods {
        body.extend(m)
    }
    u(&mut body, 0);
    let mut out = vec![0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 52];
    u(&mut out, (1 + p.entries.len()) as u16);
    for x in p.entries {
        out.extend(x)
    }
    out.extend(body);
    fs::write(env::args().nth(1).unwrap(), out).unwrap()
}
