p = 'src/fluidization.rs'
s = open(p).read()
lines = s.split('\n')
rich = '\n'.join(lines[1216:1295])
anchor = "fn richardson_fit_dual(x: [f64; 1], _s: [f64; 1], _l: [[f64; 1]; 1], _f: bool) -> Core<1> {\n    fit_dual(25.7, 0.0365, x)\n}\n"
assert anchor in s
add = ""
tail = ""
for n, a, b in [("saxena_vogel", 25.28, 0.0571), ("babu", 25.25, 0.0651), ("thonglimp", 31.6, 0.0425)]:
    add += "fn %s_fit_dual(x: [f64; 1], _s: [f64; 1], _l: [[f64; 1]; 1], _f: bool) -> Core<1> {\n    fit_dual(%s, %s, x)\n}\n" % (n, a, b)
    tail += "\n" + rich.replace("richardson", n).replace("Richardson", n.replace("_", " ").title()) + "\n"
s = s.replace(anchor, anchor + add)
s = s.rstrip('\n') + "\n" + tail
open(p, 'w').write(s)
