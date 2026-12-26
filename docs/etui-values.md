# `.etui` Value Model and Conversions

This defines the parser's value model. `etui-markup::AttributeValue` records the
lexical type; registry/lowering checks a literal against the property's expected
kind. Bindings are parsed as typed references but their runtime resolution is
not implemented yet.

## Lexical classification

| Source value | AST value | Rules |
| --- | --- | --- |
| `"hello"`, `'hello'` | `String("hello")` | Quoted values are always strings, including quoted `true`, numbers and `@path`. |
| `true`, `false` | `Boolean` | Exact lowercase tokens only. |
| `12`, `-3.5`, `1e2` | `Number(f32)` | Rust `f32` parse succeeds and the result is finite. Non-finite tokens remain strings. |
| `@draft`, `@user.name` | `Binding(BindingRef)` | Bare binding path: `@identifier(.identifier)*`. |
| `main`, `NaN`, other bare tokens | `String` | Any bare token that did not match the cases above. |
| `disabled` | no value | A valueless attribute is represented as `Attribute.value = None`. Boolean widget properties interpret presence without a value as `true`. |

An identifier starts with an ASCII letter or `_`; remaining characters may be
ASCII letters, digits or `_`. Dotted paths contain one or more nonempty
identifiers. The `@` sigil is reserved: malformed bare references such as `@`,
`@user..name` or `@1user` are parser errors. To use an at-sign-prefixed literal,
quote it: `text="@user.name"`.

Quoted strings support these escapes: `\\` (backslash), `\"` (double quote),
`\'` (single quote), `\n`, `\r` and `\t`. Unknown escapes are parser errors.
Escapes apply only within quoted attribute values, not in text content or bare
values.

## Conversion to property types

| Expected property kind | Accepted literal values |
| --- | --- |
| String | `String` only. Numbers and booleans are not stringified implicitly. |
| Number | `Number`, or a quoted `String` that parses to a finite `f32`. |
| Boolean | `Boolean`, or quoted `"true"` / `"false"`. |
| Any | Any literal type. |
| Any typed property with a binding | Binding is provisionally accepted; resolution must yield the expected property type before widget construction. |

Bare `true` is a boolean, while `"true"` is a string lexically. A Boolean
property may convert that exact quoted string to `true`; other spellings such as
`"TRUE"`, `"yes"` and `"1"` are rejected. Numeric conversion likewise rejects
NaN, infinity, overflow and nonnumeric strings.

Bindings do not contain expressions or executable code. They name a Rust-owned
value. Resolution belongs to an application-provided binding context; it must
check the resolved value against the registry's expected type and report an
error at the attribute span on missing names or type mismatch. The current
`lower(document, registry)` API has no binding context and reports a clear
resolution-context diagnostic for binding-valued properties instead of treating
the reference as a literal.

## Rust API

`AttributeValue::parse(raw, quoted)` provides lexical classification, and
`BindingRef::parse` validates a reference path. `Element::string`, `number` and
`boolean` return only matching literal values; they never coerce or resolve
bindings. Contextual quoted-number/boolean conversions happen in lowering.

Tests in `etui-markup` cover typed classification, binding syntax, malformed
references, quoted literals, property kind acceptance and the missing-runtime-
context diagnostic.
