.globl entrypoint
entrypoint:
  ldxdw r0, [r1 + 0x00]   ; load number of accounts → r0 (fail if > 0)
  ldxdw r2, [r1 + 0x08]   ; load instruction data length → r2
  add64 r1, 0x10          ; point r1 to instruction data
  call sol_log_           ; sol_log_ syscall
  exit

