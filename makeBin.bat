arm-none-eabi-objcopy -O ihex target/thumbv7em-none-eabihf/release/testCAN target/thumbv7em-none-eabihf/release/testCAN.hex
arm-none-eabi-objcopy -O binary --strip-all  target/thumbv7em-none-eabihf/release/testCAN target/thumbv7em-none-eabihf/release/testCAN.bin

rem arm-none-eabi-readelf -S target/thumbv7em-none-eabihf/release/testCAN


arm-none-eabi-objcopy -O ihex target/thumbv7em-none-eabihf/debug/testCAN testCAN_dtarget/thumbv7em-none-eabihf/debug/.hex
arm-none-eabi-objcopy -O binary --strip-all  target/thumbv7em-none-eabihf/debug/testCAN target/thumbv7em-none-eabihf/debug/testCAN_d.bin



