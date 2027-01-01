*> Array history entry of the C library. The sample table holds COMP-2 values.
*> CALL RM-BASSET-HISTORY-FORCE USING BY REFERENCE history BY VALUE count
*> BY VALUE dt BY VALUE diameter BY VALUE rho-fluid BY VALUE mu
*> BY REFERENCE result BY REFERENCE RM-ERROR-DETAIL RETURNING status.
*> count has the C size_t width; use BINARY-LONG UNSIGNED on a 32-bit ABI,
*> or BINARY-DOUBLE UNSIGNED on a 64-bit ABI. The other values are COMP-2.
78 RM-BASSET-HISTORY-FORCE VALUE "rm_fluidparticles_basset_history_force".
