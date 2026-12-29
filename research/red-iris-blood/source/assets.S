.section .rdata,"dr"
.balign 16
.globl asset0
asset0:
.incbin "art/cells.bin"
.byte 0
.balign 16
.globl asset1
asset1:
.incbin "art/code.bin"
.byte 0
.balign 16
.globl asset2
asset2:
.incbin "art/iris.bin"
.byte 0
.balign 16
.globl asset3
asset3:
.incbin "eye.vert"
.byte 0
.balign 16
.globl asset4
asset4:
.incbin "eye.frag"
.byte 0
