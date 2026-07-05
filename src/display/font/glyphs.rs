//! 字形表

use crate::display::font::{Char, Glyph};
use crate::glyph;

// 字符常量
pub const SPACE: Char = Char(0);
pub const N0: Char = Char(1);
pub const N1: Char = Char(2);
pub const N2: Char = Char(3);
pub const N3: Char = Char(4);
pub const N4: Char = Char(5);
pub const N5: Char = Char(6);
pub const N6: Char = Char(7);
pub const N7: Char = Char(8);
pub const N8: Char = Char(9);
pub const N9: Char = Char(10);
pub const A: Char = Char(11);
pub const B: Char = Char(12);
pub const C: Char = Char(13);
pub const D: Char = Char(14);
pub const E: Char = Char(15);
pub const F: Char = Char(16);
pub const G: Char = Char(17);
pub const H: Char = Char(18);
pub const I: Char = Char(19);
pub const J: Char = Char(20);
pub const K: Char = Char(21);
pub const L: Char = Char(22);
pub const M: Char = Char(23);
pub const N: Char = Char(24);
pub const O: Char = Char(25);
pub const P: Char = Char(26);
pub const Q: Char = Char(27);
pub const R: Char = Char(28);
pub const S: Char = Char(29);
pub const T: Char = Char(30);
pub const U: Char = Char(31);
pub const V: Char = Char(32);
pub const W: Char = Char(33);
pub const X: Char = Char(34);
pub const Y: Char = Char(35);
pub const Z: Char = Char(36);
pub const A1: Char = Char(37);
pub const A2: Char = Char(38);
pub const A3: Char = Char(39);
pub const A4: Char = Char(40);
pub const F1: Char = Char(41);
pub const F2: Char = Char(42);
pub const F3: Char = Char(43);
pub const F4: Char = Char(44);
pub const T1: Char = Char(45);
pub const T2: Char = Char(46);
pub const T3: Char = Char(47);
pub const T4: Char = Char(48);
pub const I1: Char = Char(49);
pub const I2: Char = Char(50);
pub const I3: Char = Char(51);
pub const I4: Char = Char(52);
pub const O1: Char = Char(53);
pub const O2: Char = Char(54);
pub const O3: Char = Char(55);
pub const O4: Char = Char(56);
pub const L1: Char = Char(57);
pub const L2: Char = Char(58);
pub const L3: Char = Char(59);
pub const L4: Char = Char(60);
pub const L5: Char = Char(61);
pub const L6: Char = Char(62);
pub const COLON: Char = Char(63);
pub const DOT: Char = Char(64);
pub const DROP: Char = Char(65);
pub const PIPE: Char = Char(66);
pub const HASH: Char = Char(67);
pub const PLUS: Char = Char(68);
pub const MINUS: Char = Char(69);
pub const EQUAL: Char = Char(70);
pub const LANGLE: Char = Char(71);
pub const RANGLE: Char = Char(72);
pub const LBRACKET: Char = Char(73);
pub const RBRACKET: Char = Char(74);

/// 256 槽字形表
pub static GLYPH_TABLE: [Glyph; 256] = {
    let g = Glyph::new(0, 2);
    let mut t = [g; 256];
    t[SPACE.0 as usize] = g;
    // 数字
    t[N0.0 as usize] = glyph!(3, skip=2; "###","#-#","#-#","#-#","###");
    t[N1.0 as usize] = glyph!(3, skip=2; "-#-","##-","-#-","-#-","###");
    t[N2.0 as usize] = glyph!(3, skip=2; "###","--#","###","#--","###");
    t[N3.0 as usize] = glyph!(3, skip=2; "###","--#","###","--#","###");
    t[N4.0 as usize] = glyph!(3, skip=2; "#-#","#-#","###","--#","--#");
    t[N5.0 as usize] = glyph!(3, skip=2; "###","#--","###","--#","###");
    t[N6.0 as usize] = glyph!(3, skip=2; "###","#--","###","#-#","###");
    t[N7.0 as usize] = glyph!(3, skip=2; "###","--#","-##","--#","--#");
    t[N8.0 as usize] = glyph!(3, skip=2; "###","#-#","###","#-#","###");
    t[N9.0 as usize] = glyph!(3, skip=2; "###","#-#","###","--#","###");
    // 字母
    t[A.0 as usize] = glyph!(5, skip=2; "####-","----#","-####","#---#","-####");
    t[B.0 as usize] = glyph!(5, skip=0; "#----", "#----", "#-##-","##--#","#---#","#---#","####-");
    t[C.0 as usize] = glyph!(5, skip=2; "-###","#---","#---","#---","-###");
    t[D.0 as usize] = glyph!(5, skip=0; "----#", "----#", "-##-#","#--##","#---#","#---#","-####");
    t[E.0 as usize] = glyph!(5, skip=2; "-###-","#---#","#####","#----","-####");
    t[F.0 as usize] = glyph!(5, skip=0; "--##","-#--","####","-#--","-#--","-#--","-#--");
    t[G.0 as usize] = glyph!(5, skip=2; "-####","#---#","#---#","-####","----#", "####-");
    t[H.0 as usize] = glyph!(5, skip=0; "#----","#----","#-##-","##--#","#---#","#---#","#---#",);
    t[I.0 as usize] = glyph!(1, skip=0; "#","-","#","#","#","#","#");
    t[J.0 as usize] = glyph!(2, skip=0; "-#","--","-#","-#","-#","-#","-#", "-#", "##");
    t[K.0 as usize] = glyph!(4, skip=2; "#--#","#-#-","##--","#-#-","#--#");
    t[L.0 as usize] = glyph!(2, skip=0; "##", "-#","-#","-#","-#","-#", "-#");
    t[M.0 as usize] = glyph!(5, skip=2; "##-#-","#-#-#","#-#-#","#---#","#---#");
    t[N.0 as usize] = glyph!(5, skip=2; "####-","#---#","#---#","#---#","#---#");
    t[O.0 as usize] = glyph!(5, skip=2; "-###-","#---#","#---#","#---#","-###-");
    t[P.0 as usize] = glyph!(5, skip=2; "#-##-","##--#","#---#","####-","#----","#----");
    t[Q.0 as usize] = glyph!(5, skip=2; "-##-#","#--##","#---#","-####","----#", "----#");
    t[R.0 as usize] = glyph!(5, skip=2; "#-##-","##--#","#----","#----","#----");
    t[S.0 as usize] = glyph!(5, skip=2; "-####","#----","-###-","----#","####-");
    t[T.0 as usize] = glyph!(3, skip=0; "-#-","-#-","###","-#-","-#-", "-#-", "-##");
    t[U.0 as usize] = glyph!(5, skip=2; "#---#","#---#", "#---#","#---#","-####");
    t[V.0 as usize] = glyph!(5, skip=2; "#---#","#---#","#---#","-#-#-","--#--");
    t[W.0 as usize] = glyph!(5, skip=2; "#---#","#---#","#-#-#","#-#-#","-####");
    t[X.0 as usize] = glyph!(5, skip=2; "#---#","-#-#-","--#--","-#-#-","#---#");
    t[Y.0 as usize] = glyph!(5, skip=2; "#---#","#---#","#---#","-####","----#", "####-");
    t[Z.0 as usize] = glyph!(5, skip=2; "#####","---#-","--#--","--#--","#####");
    // 角符
    t[A1.0 as usize] = glyph!(5, skip=2; "#----", "#----", "#----", "#----", "#####");
    t[A2.0 as usize] = glyph!(5, skip=2; "#####", "----#", "----#", "----#", "----#");
    t[A3.0 as usize] = glyph!(5, skip=2; "----#", "----#", "----#", "----#", "#####");
    t[A4.0 as usize] = glyph!(5, skip=2; "#####", "#----", "#----","#----", "#----");
    // 围符
    t[F1.0 as usize] = glyph!(5, skip=2; "#---#", "#---#", "#---#", "#---#", "#####");
    t[F2.0 as usize] = glyph!(5, skip=2; "#####", "----#", "----#", "----#", "#####");
    t[F3.0 as usize] = glyph!(5, skip=2; "#####", "#---#", "#---#", "#---#", "#---#");
    t[F4.0 as usize] = glyph!(5, skip=2; "#####", "#----", "#----", "#----", "#####");
    // 锥符
    t[T1.0 as usize] = glyph!(5, skip=2; "#####", "--#--" ,"--#--", "--#--", "--#--");
    t[T2.0 as usize] = glyph!(5, skip=2; "--#--", "--#--", "--#--", "--#--", "#####");
    t[T3.0 as usize] = glyph!(5, skip=2; "#----", "#----", "#####", "#----", "#----");
    t[T4.0 as usize] = glyph!(5, skip=2; "----#", "----#", "#####", "----#", "----#");
    // 流符
    t[I1.0 as usize] = glyph!(5, skip=2; "#####", "--#--", "--#--", "--#--", "#####");
    t[I2.0 as usize] = glyph!(5, skip=2; "#---#", "#---#", "#####", "#---#", "#---#");
    t[I3.0 as usize] = glyph!(5, skip=2; "#####", "#---#", "#---#", "#---#", "#####");
    t[I4.0 as usize] = glyph!(5, skip=2; "-#-#-", "##-##", "-----", "##-##", "-#-#-");
    // 灵符
    t[O1.0 as usize] = glyph!(5, skip=2; "##-##", "#---#", "--#--", "#---#", "##-##");
    t[O2.0 as usize] = glyph!(5, skip=2; "###-#", "----#", "#-#-#", "#---#", "#-###");
    t[O3.0 as usize] = glyph!(5, skip=2; "-###-", "#---#", "#-#-#", "#---#", "-###-");
    t[O4.0 as usize] = glyph!(5, skip=2; "#-###", "#----", "#-#-#", "----#", "###-#");
    // 位符
    t[L1.0 as usize] = glyph!(5, skip=2; "--#--", "-#-#-", "#---#", "-#-#-", "--#--");
    t[L2.0 as usize] = glyph!(5, skip=2; "#-#-#", "--#--", "#####", "--#--", "#-#-#");
    t[L3.0 as usize] = glyph!(5, skip=2; "#####", "----#", "#####", "----#", "#####");
    t[L4.0 as usize] = glyph!(5, skip=2; "#####", "#----", "#####", "#----", "#####");
    t[L5.0 as usize] = glyph!(5, skip=2; "#####", "#-#-#", "#-#-#", "#-#-#", "#-#-#");
    t[L6.0 as usize] = glyph!(5, skip=2; "#-#-#", "#-#-#", "#-#-#", "#-#-#", "#####");
    // 标点
    t[COLON.0 as usize] = glyph!(1, skip=3; "#","-","#");
    t[DOT.0 as usize] = glyph!(1, skip=6; "#");
    t[DROP.0 as usize] = glyph!(1, skip=2; "#", "#");
    t[PIPE.0 as usize] = glyph!(1, skip=2; "#","#","#","#","#");
    t[HASH.0 as usize] = glyph!(5, skip=2; "-#-#-","#####","-#-#-","#####","-#-#-");
    t[PLUS.0 as usize] = glyph!(3, skip=3; "-#-","###","-#-");
    t[MINUS.0 as usize] = glyph!(3, skip=4; "###");
    t[EQUAL.0 as usize] = glyph!(3, skip=3; "###","---","###");
    t[LANGLE.0 as usize] = glyph!(2, skip=2; "##","#-");
    t[RANGLE.0 as usize] = glyph!(2, skip=5; "-#","##");
    t[LBRACKET.0 as usize] = glyph!(2, skip=2; "##","#-","#-","#-","##");
    t[RBRACKET.0 as usize] = glyph!(2, skip=2; "##","-#","-#","-##","##");
    t
};

/// ASCII → Char 映射表
pub static ASCII_MAP: [Option<Char>; 128] = {
    let mut t = [None; 128];
    t[b' ' as usize] = Some(SPACE);
    t[b'0' as usize] = Some(N0);
    t[b'1' as usize] = Some(N1);
    t[b'2' as usize] = Some(N2);
    t[b'3' as usize] = Some(N3);
    t[b'4' as usize] = Some(N4);
    t[b'5' as usize] = Some(N5);
    t[b'6' as usize] = Some(N6);
    t[b'7' as usize] = Some(N7);
    t[b'8' as usize] = Some(N8);
    t[b'9' as usize] = Some(N9);
    t[b'a' as usize] = Some(A);
    t[b'b' as usize] = Some(B);
    t[b'c' as usize] = Some(C);
    t[b'd' as usize] = Some(D);
    t[b'e' as usize] = Some(E);
    t[b'f' as usize] = Some(F);
    t[b'g' as usize] = Some(G);
    t[b'h' as usize] = Some(H);
    t[b'i' as usize] = Some(I);
    t[b'j' as usize] = Some(J);
    t[b'k' as usize] = Some(K);
    t[b'l' as usize] = Some(L);
    t[b'm' as usize] = Some(M);
    t[b'n' as usize] = Some(N);
    t[b'o' as usize] = Some(O);
    t[b'p' as usize] = Some(P);
    t[b'q' as usize] = Some(Q);
    t[b'r' as usize] = Some(R);
    t[b's' as usize] = Some(S);
    t[b't' as usize] = Some(T);
    t[b'u' as usize] = Some(U);
    t[b'v' as usize] = Some(V);
    t[b'w' as usize] = Some(W);
    t[b'x' as usize] = Some(X);
    t[b'y' as usize] = Some(Y);
    t[b'z' as usize] = Some(Z);
    t[b'L' as usize] = Some(A1);
    t[b'A' as usize] = Some(A2);
    t[b'E' as usize] = Some(A3);
    t[b'R' as usize] = Some(A4);
    t[b'U' as usize] = Some(F1);
    t[b'B' as usize] = Some(F2);
    t[b'N' as usize] = Some(F3);
    t[b'C' as usize] = Some(F4);
    t[b'T' as usize] = Some(T1);
    t[b'D' as usize] = Some(T2);
    t[b'P' as usize] = Some(T3);
    t[b'Q' as usize] = Some(T4);
    t[b'I' as usize] = Some(I1);
    t[b'H' as usize] = Some(I2);
    t[b'O' as usize] = Some(I3);
    t[b'X' as usize] = Some(I4);
    t[b'F' as usize] = Some(O1);
    t[b'G' as usize] = Some(O2);
    t[b'J' as usize] = Some(O3);
    t[b'K' as usize] = Some(O4);
    t[b'M' as usize] = Some(L1);
    t[b'S' as usize] = Some(L2);
    t[b'V' as usize] = Some(L3);
    t[b'W' as usize] = Some(L4);
    t[b'Y' as usize] = Some(L5);
    t[b'Z' as usize] = Some(L6);
    t[b':' as usize] = Some(COLON);
    t[b'.' as usize] = Some(DOT);
    t[b'\'' as usize] = Some(DROP);
    t[b'|' as usize] = Some(PIPE);
    t[b'#' as usize] = Some(HASH);
    t[b'+' as usize] = Some(PLUS);
    t[b'-' as usize] = Some(MINUS);
    t[b'=' as usize] = Some(EQUAL);
    t[b'<' as usize] = Some(LANGLE);
    t[b'>' as usize] = Some(RANGLE);
    t[b'[' as usize] = Some(LBRACKET);
    t[b']' as usize] = Some(RBRACKET);
    t
};

/// 默认前景色表——小写白(0x0F), 大写青(0x0B), 标点天蓝(0x09)
pub static FG_TABLE: [u8; 256] = {
    let mut t = [0x0B_u8; 256]; // 默认青色
    t[SPACE.0 as usize] = 0x0F;
    let white: &[Char] = &[
        N0, N1, N2, N3, N4, N5, N6, N7, N8, N9, A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q,
        R, S, T, U, V, W, X, Y, Z,
    ];
    let mut i = 0;
    while i < white.len() {
        t[white[i].0 as usize] = 0x0F;
        i += 1;
    }
    let sky: &[Char] = &[
        COLON, DOT, DROP, PIPE, HASH, PLUS, MINUS, EQUAL, LANGLE, RANGLE, LBRACKET, RBRACKET,
    ];
    let mut i = 0;
    while i < sky.len() {
        t[sky[i].0 as usize] = 0x09;
        i += 1;
    }
    t
};
