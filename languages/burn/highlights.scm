(line_comment) @comment
(block_comment) @comment

(string) @string
(escape_sequence) @string.escape
(interpolation
  "${" @punctuation.special
  "}" @punctuation.special)

(number) @number
(boolean) @boolean
(null) @constant
(self) @variable.special

(type_identifier) @type
(definition_kind) @keyword
(modifier) @keyword
(enum_variant . (identifier) @constant)

(import_alias
  name: (identifier) @module)

(annotation
  "@" @attribute
  name: (identifier) @attribute)

(function_declaration
  name: (identifier) @function)
(object_method
  name: (identifier) @function)
(call_expression
  function: (identifier) @function)
(call_expression
  function: (member_expression
    property: (property_identifier) @function.method))
(new_expression
  type: (type_identifier) @constructor)
(struct_literal
  type: (type_identifier) @constructor)

(parameter
  name: (identifier) @variable)
(field_declaration
  name: (identifier) @property)
(field_initializer
  name: (identifier) @property)
(member_expression
  property: (property_identifier) @property)
(named_argument
  name: (identifier) @property)

((identifier) @constant
  (#match? @constant "^[A-Z][A-Z0-9_]+$"))

[
  "fun"
  "var"
  "const"
  "def"
  "import"
  "new"
  "await"
  "is"
  "as"
  "as?"
  "unsafe"
  "asm"
] @keyword

(asm_section
  target: (identifier) @label)
(asm_text) @string.special
(asm_operand) @variable

[
  "if"
  "else"
  "while"
  "for"
  "in"
  "return"
  "match"
  "throw"
  "try"
  "catch"
  "finally"
] @keyword

(try_expression "?" @operator)

(break_statement) @keyword
(continue_statement) @keyword

[
  "="
  "+="
  "-="
  "*="
  "/="
  "%="
  "&="
  "|="
  "^="
  "<<="
  ">>="
  ">>>="
  "=="
  "!="
  "<"
  ">"
  "<="
  ">="
  "&&"
  "||"
  "!"
  "+"
  "-"
  "*"
  "/"
  "%"
  "&"
  "|"
  "^"
  "~"
  "<<"
  ">>"
  ">>>"
  "??"
  "!!"
  ".."
  "..="
  "=>"
  "->"
  "?"
] @operator

[
  "("
  ")"
  "["
  "]"
  "{"
  "}"
] @punctuation.bracket

[
  ","
  "."
  "?."
  ":"
  "::"
  ";"
] @punctuation.delimiter
