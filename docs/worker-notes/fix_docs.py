"""One-off: backtick std_dev in the generated wrapper docs."""

for path in ("src/drag_shape.rs", "src/transient.rs"):
    text = open(path, encoding="utf-8").read()
    text = text.replace("value, std_dev and warning.", "value, `std_dev` and warning.")
    open(path, "w", encoding="utf-8").write(text)
