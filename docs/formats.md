# CNF layout

Genie 2000 saves a count as a CNF file. The format has no public description.
This is the part that [cnf.rs](../crates/fluxfoil/src/file/cnf.rs) reads, as
found in files that Genie wrote. Every integer is little-endian, and offsets that
start with `0x` are hexadecimal.

## Sections

The section headers start at `0x70`, and each is `0x30` long. An identifier of 0
ends the list.

| Offset in the header | Type | Holds |
| --- | --- | --- |
| `0x00` | u32 | identifier: `0x12000` for the parameters, `0x12005` for the counts |
| `0x0A` | u32 | where the section starts in the file |

A section repeats its header at its start, so its content begins `0x30` later.

## Parameters

Two offsets in that repeated header, counted from the start of its content,
lead to the energy scale and the times.

| Offset in the header | Type | Leads to |
| --- | --- | --- |
| `0x22` | u16 | the energy scale |
| `0x24` | u16 | the times |

| Place | Offset | Type | Holds |
| --- | --- | --- | --- |
| content | `0x8A` | u8 | number of channels over 256 |
| energy scale | `0x44` | 4 × real | energy in keV as a polynomial in the channel |
| times | `0x01` | u64 | start of the count |
| times | `0x09` | u64 | real time |
| times | `0x11` | u64 | live time |

A time is a number of steps of 100 ns. The start counts from 17 November 1858, on
the local clock of the computer. The real and live times are stored as negative
numbers.

A real is a PDP-11 number of 32 bits. With its two 16-bit words swapped, it is an
IEEE 754 number four times as large.

## Counts

The counts start `0x1D0` into the content of their section, as one u32 for each
channel. The first is channel 1.
