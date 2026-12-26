# Blood Language

A small interpreter for the fictional **Blood** programming language.

## Run

```powershell
python blood.py example.blood
```

Start an interactive session:

```powershell
python blood.py
```

## Syntax

```blood
# Comment
let count = 5
count = count - 1

print(count)

if (count > 0) {
    print("positive")
} else {
    print("not positive")
}

while (count < 10) {
    count = count + 1
}
```

Supported values are integers, strings, and booleans (`true`, `false`). Operators include
`+`, `-`, `*`, `/`, `%`, `==`, `!=`, `<`, `>`, `<=`, and `>=`.

## Test

```powershell
python -m unittest -v
```
