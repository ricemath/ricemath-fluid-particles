/* Registration text of the uncertain (_U) functions: the includer defines UREG(name, id, type, names, help).
 * A shape that has no uncertain form (a drag law code is an integer) gives no entry. */
#define UHELP " Result: row of value, std_dev, note; one std_dev cell follows each input, empty counts as 0."
#define UREG_UNARY(name, id, help) UREG(name, id, "QBB$", "a,a_std_dev", help UHELP)
#define UREG_BINARY(name, id, help) UREG(name, id, "QBBBB$", "a,b,a_std_dev,b_std_dev", help UHELP)
#define UREG_TERNARY(name, id, help) UREG(name, id, "QBBBBBB$", "a,b,c,a_std_dev,b_std_dev,c_std_dev", help UHELP)
#define UREG_QUATERNARY(name, id, help) UREG(name, id, "QBBBBBBBB$", "a,b,c,d,a_std_dev,b_std_dev,c_std_dev,d_std_dev", help UHELP)
#define UREG_QUINARY(name, id, help) UREG(name, id, "QBBBBBBBBBB$", "a,b,c,d,e,a_std_dev,b_std_dev,c_std_dev,d_std_dev,e_std_dev", help UHELP)
#define UREG_SENARY(name, id, help) UREG(name, id, "QBBBBBBBBBBBB$", "a,b,c,d,e,f,a_std_dev,b_std_dev,c_std_dev,d_std_dev,e_std_dev,f_std_dev", help UHELP)
#define UREG_LAW3(name, id, help)
#define UREG_LAW4(name, id, help)
#define UREG_LAW7(name, id, help)
