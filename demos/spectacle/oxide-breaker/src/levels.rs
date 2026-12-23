//! The walls. `r` is rust, `i` is iron, `u` is unsafe and `#` never breaks.

pub const COLUMNS: usize = 12;
pub const ROWS: usize = 12;

pub const LEVELS: [&str; 5] = [
    "
............
............
rrrrrrrrrrrr
rrrrrrrrrrrr
..rrruurrr..
...rrrrrr...
....rrrr....",
    "
............
r..........r
rr...uu...rr
rrr..ii..rrr
rrrriiiirrrr
rrr..ii..rrr
rr...uu...rr
r..........r",
    "
............
.iiiiiiiiii.
.irrrrrrrri.
.ir..uu..ri.
.ir.urru.ri.
.ir..uu..ri.
.irrrrrrrri.
.....rr.....",
    "
............
u..r..r..r.u
#rr#rr#rr#rr
.ii.ii.ii.ii
rr#rr#rr#rr#
.ii.ii.ii.ii
#rr#rr#rr#rr
u..r..r..r.u",
    "
...rr..rr...
..rrrrrrrr..
.rriurriurr.
.rriirriirr.
rrrrrrrrrrrr
r.rrruurrr.r
r.r......r.r
...ii..ii...",
];
