# Introduction

## What Marquage
Marquage is an efficient and easy-to-read markup language. Its syntaxes are similar to JSON, but provide powerful expression ability, including native-supported comment, strings without quotes, etc.
Its interpreter is built in Rust, so it has high-performance and is safe.

## Why Marquage
There already has many markup language, such as `JSON`, `YAML` and `TOML`. `Marquage` is not designed to replace them, but **provide a totally new way to store data, manage your config files and transfer data.**

# Tutorial
We provide clear tutorial to tell you how to build a `marquage` file.
## Syntax
### Data type
There nine different data types:
|Type|Literal|
|:----:|:----------:|
|Void|void|
|RawString|string|
|QuotedString|"string"|
|UnsignedIntegerNumber|1|
|SignedIntegerNumber|-1|
|FloatNumber|0.1|
|Boolean|true, false|
|Array|[]|
|Object|{}|

**Note**: Interpreter can not distinguish whether a positive integer number has a sign or not. We will fix it in the future.

### Basic Syntax
In Marquage, **every entry must have key and value**. That's means a standard `Marquage` file is composed of different entries. We call entry block.

For example:
```marquage
block = "I am a block"; # This is a valid block
```

Like C-styled programme language, a semicolon is a must behind an entry. If not, interpreter will complain about it. **Specially**, there is no need to put a semicolon behind an object, for it has clear boundary to identify.

For example:
For example:
```marquage
block = "I am a block without semicolon"
                                        ^
                                        Missing semicolon

object = {
  hello = world;
}
 ^
 No semicolon here
```

Here comes array. In `Marquage`, an array could hold different types, like `["string", 1, 1.0, true, void]`. **Specially**, a following comma is allowed: `["string",]`. Also an object can be an element in an array.

For example: 
```marquage
array = [
  {
    hello = world;
  }
];
```
### Advanced Syntax
#### string
Actually, there are two ways representing a string: raw string and quoted string.
```marquage
string = raw_string;
string2 = "quoted_string";
escaped = "quote \" slash \\ newline \n tab \t";
```
#### void
To create a null value, you can:
```marquage
null_value = void;
```
#### Compound types
`Marquage` provides nested object and array parsing ability:
```marquage
object = {
  string = "string";
  number = 1;
  bool = true;
  null = void;
  array = [1,2,3];
}

array = ["hello", "world", {
  name = "Alice";
  age = 20;
}];
```

#### Built-in functions
All built-in function calls start with `@`. Built-in calls are expanded on the
source text before parsing, so the result participates in normal parsing.

Currently the only built-in is `@include("PATH")`. It copies the content of the
specified file directly into the current file:
```marquage
@include("common.mq")

server = {
  @include("server-config.mq")
}
```
- Relative paths are resolved against the directory of the file containing the
  call (for `from_str`, against the current working directory). Absolute paths
  are used as-is.
- Included files may contain `@include` calls themselves. Cycles and nesting
  deeper than 128 levels are errors.
- Calls inside comments and quoted strings are not expanded. A bare `@name`
  without `(` is still an ordinary raw string.
- Arguments may be quoted strings or raw strings; multiple arguments are comma
  separated. Unknown functions, malformed calls and unreadable files are
  reported as errors at the call site.

#### Repeated keys
A key is allowed to be defined more than once. All of its values are collected into an array:
```marquage
tag = "rust";
tag = "marquage";
```
is equivalent to `tag = ["rust", "marquage"];`.

Note that an existing array is not flattened, so the array's length always equals the count of the key's definitions:
```marquage
pair = [1, 2];
pair = [3, 4];
```
gives `[[1, 2], [3, 4]]` instead of `[1, 2, 3, 4]`.

## Library usage
```rust
use marquage::{ from_str, Generate, Parse };

#[derive(Parse, Generate, Debug)]
struct Person{
  name: String,
  age: u8,
  email: String,
  married: bool,
}

let data = r###"
name = "Alice";
age = 20;
email = "alice@example.com";
married = false;
"###;
println!("{:?}", from_str::<Person>(data).unwrap());

```

## Error reporting
`Error::report` renders a parse error against the source it came from, in a
`rustc`-like format: the message, the position and the offending line with a
caret under the token.
```rust
use marquage::{data::Value, from_str};

let data = "age = ;";
if let Err(error) = from_str::<Value>(data) {
  eprint!("{}", error.report(data));
}
```
prints:
```text
error: expect a value, but found ;
 --> 1:7
  |
1 | age = ;
  |       ^ expected a value
```
Errors that carry no source range (type casting, I/O, invalid UTF-8) are
rendered as a single `error:` line.
