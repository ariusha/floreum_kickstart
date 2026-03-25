OUTPUT_FORMAT(elf64-x86-64)
ENTRY(_start)
. = 0x400000;
SECTIONS
{
    .text : ALIGN(4096) {
        *(.text .text.*)
        *(.gnu.linkonce.t.*)
    } :text
    .rodata : ALIGN(4096) {
        *(.rodata .rodata.*)
        *(.gnu.linkonce.r.*)
    } :rodata
    .eh_frame : ALIGN(8) {
        *(.eh_frame)
    } :rodata
    .gcc_except_table : ALIGN(8) {
        *(.gcc_except_table .gcc_except_table.*)
    } :rodata
    .data : ALIGN(4096) {
        *(.data .data.*)
        *(.gnu.linkonce.d.*)
    } :data
    .tdata : ALIGN(4096) {
        *(.tdata .tdata.*)
        *(.gnu.linkonce.td.*)
    } :tls
    .tbss : ALIGN(4096) {
        *(.tbss .tbss.*)
        *(.gnu.linkonce.tb.*)
    } :tls
    .bss : ALIGN(4096) {
        *(.bss .bss.*)
        *(.gnu.linkonce.b.*)
        *(COMMON)
        . = ALIGN(4096);
    } :data
    . = 0x0000800000000000 - 16384
    .stack_space : ALIGN(4096) {
        . = 0x0000800000000000;
        .stack = .;
    } :data
    . = ALIGN(4096);
    _end = .;
}
PHDRS
{
    text   PT_LOAD FLAGS(5);
    rodata PT_LOAD FLAGS(4);
    data   PT_LOAD FLAGS(6);
    tls    PT_TLS  FLAGS(6);
}