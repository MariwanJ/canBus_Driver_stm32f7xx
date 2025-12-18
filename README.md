# canBus_Driver_stm32f7xx
stm32f767zi  CAN bus driver  - RUST 

The implementation is not fully tested. It worked for basic communication between CAN1 and CAN2, but the filter feature hasn’t been tested at all.

The driver uses a register-based approach, and creating the CAN Bus driver is quite complex.

Please remember that if the CAN hardware fails under certain conditions, you will need to reset the hardware; software cannot fix the issue.

### Note: 
Use it at your own risk. BUG-Free code here is not guaranteed.


Mariwan