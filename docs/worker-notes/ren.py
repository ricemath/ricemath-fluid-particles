import re
p="tests/uncertain.rs"
s=open(p).read()
i=s.index("// ---- Part 3: fluidization fits")
head,t=s[:i],s[i:]
t=re.sub(r"\bmc_std\b","p3_mc",t)
t=re.sub(r"\bwarned\b","p3_warned",t)
t=re.sub(r"\bunavailable\(&","p3_unavail(&",t)
t=t.replace("fn unavailable(","fn p3_unavail(")
t=re.sub(r"\bm\(","p3m(",t)
t=t.replace("fn p3m(v","fn p3m(v")
open(p,"w").write(head+t)
