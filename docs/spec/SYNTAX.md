# SYNTAX v0.1 (draft)

Notasi EBNF. Parser: recursive descent; ekspresi dengan Pratt parser.

## Leksikal
```ebnf
letter      = "A".."Z" | "a".."z" ;
digit       = "0".."9" ;
ident       = (letter | "_"), {letter | digit | "_"} ;   (* "_" saja = wildcard *)
int_lit     = digit, {digit | "_"} ;
float_lit   = int_lit, ".", int_lit, [("e"|"E"), ["+"|"-"], int_lit] ;
string_lit  = '"', {char | escape}, '"' ;
escape      = "\", ("n" | "t" | "r" | "0" | "\" | '"') ;
bool_lit    = "true" | "false" ;
```
Komentar: `//` satu baris, `/* */` boleh bersarang.

**Keyword:** `let var const fn struct enum trait impl module import pub return if else match for in while loop break continue async await unsafe extern true false self Self mut as`
**Dicadangkan:** `class actor comptime protected private type spawn parallel macro where`
`Some`, `None`, `Ok`, `Err` adalah nama prelude, bukan keyword.

## Akhir statement (D-02)
`NL` = newline, `;`, atau tepat sebelum `}`.
Newline **diabaikan** bila:
- berada di dalam `()` atau `[]`;
- baris berakhir dengan operator biner, `,`, `.`, atau `=`;
- baris berikutnya diawali `.` atau `else`.

## Deklarasi
```ebnf
program     = {import_decl}, {item} ;
import_decl = "import", path, NL ;
path        = ident, {".", ident} ;
item        = {attribute}, ["pub"], (fn_decl | struct_decl | enum_decl | trait_decl
              | impl_decl | const_decl | module_decl | extern_block) ;
attribute   = "@", ident, ["(", [literal | ident, {",", (literal | ident)}], ")"] ;
module_decl = "module", ident, "{", {item}, "}" ;
const_decl  = "const", ident, [":", type], "=", expr, NL ;
fn_sig      = ["async"], "fn", ident, [generics], "(", [params], ")", ["->", type] ;
fn_decl     = fn_sig, (block | "=", expr, NL) ;
params      = param, {",", param}, [","] ;
param       = ["&", ["mut"]], "self" | ident, ":", type ;
generics    = "<", generic, {",", generic}, ">" ;
generic     = ident, [":", path, {"+", path}] ;
struct_decl = "struct", ident, [generics], "{", {["pub"], ident, ":", type, (NL | ",")}, "}" ;
enum_decl   = "enum", ident, [generics], "{", {variant, (NL | ",")}, "}" ;
variant     = ident, ["(", type, {",", type}, ")"] ;
trait_decl  = "trait", ident, [generics], "{", {fn_sig, (block | NL)}, "}" ;
impl_decl   = "impl", [generics], type, ["for", type], "{", {["pub"], fn_decl}, "}" ;
extern_block= "extern", string_lit, "{", {fn_sig, NL}, "}" ;
```

## Statement
```ebnf
block     = "{", {stmt}, "}" ;   (* expr_stmt terakhir tanpa ";" = nilai block *)
stmt      = ("let" | "var"), ident, [":", type], "=", expr, NL
          | "return", [expr], NL
          | "break", NL | "continue", NL
          | "while", expr, block
          | "for", ident, "in", expr, block
          | "loop", block
          | expr, [assign_op, expr], NL ;
assign_op = "=" | "+=" | "-=" | "*=" | "/=" | "%=" ;
```
Assignment adalah statement (D-06), bukan expression; compound assignment tersedia untuk operator aritmetika.
Sisi kiri assignment diperiksa di semantic analysis (harus place yang mutable).

## Ekspresi (precedence rendah → tinggi)
```ebnf
expr       = or, ["??", expr] ;                      (* asosiatif kanan *)
or         = and, {"||", and} ;
and        = equality, {"&&", equality} ;
equality   = comparison, [("==" | "!="), comparison] ;        (* non-asosiatif *)
comparison = bit_or, [("<" | ">" | "<=" | ">="), bit_or] ;    (* non-asosiatif *)
bit_or     = bit_xor, {"|", bit_xor} ;
bit_xor    = bit_and, {"^", bit_and} ;
bit_and    = shift, {"&", shift} ;
shift      = term, {("<<" | ">>"), term} ;
term       = factor, {("+" | "-"), factor} ;
factor     = cast, {("*" | "/" | "%"), cast} ;
cast       = unary, {"as", type} ;
unary      = ("!" | "-" | "~" | "&", ["mut"]), unary | postfix ;
postfix    = ["await"], primary, {suffix}, {"?", {suffix}} ;
suffix     = "(", [args], ")" | ".", ident | "[", expr, "]" ;
args       = expr, {",", expr}, [","] ;
primary    = literal | ident | "self" | "(", [expr], ")" | "[", [args], "]"
           | struct_lit | if_expr | match_expr | ["unsafe"], block ;
struct_lit = path, "{", [field, {",", field}, [","]], "}" ;
field      = ident, ":", expr ;
if_expr    = "if", expr, block, ["else", (if_expr | block)] ;
match_expr = "match", expr, "{", {pattern, "=>", expr, (NL | ",")}, "}" ;
pattern    = "_" | literal | ident, ["(", pattern, {",", pattern}, ")"] ;
literal    = int_lit | float_lit | string_lit | bool_lit ;
```
- `await a()?` = `(await a())?` (D-18).
- Struct literal (D-07): bentuk `Player { name: n, health: 100 }`; dilarang tanpa kurung di kepala `if`/`while`/`for`/`match`.
- Nama polos di pattern = variant bila cocok dengan tipe yang dicocokkan, selain itu binding (lint bila berhuruf kapital) (D-07).
- Tidak ada type argument eksplisit di call (D-10).

## Tipe (tanpa left recursion)
```ebnf
type      = type_atom, {"?"} ;
type_atom = path, ["<", type, {",", type}, ">"]
          | "&", ["mut"], type_atom
          | "[", type, "]"
          | "(", [type, {",", type}], ")"
          | "fn", "(", [type, {",", type}], ")", "->", type ;
```
`&T?` berarti `(&T)?`. Parser memecah token `>>` dan `??` saat dalam konteks tipe.

## Belum ada di grammar
Lambda/closure, destructuring, slicing, range, lifetime annotation, macro, compile-time block, operator overloading, async generator. Tambahkan sebelum fase yang membutuhkannya.
