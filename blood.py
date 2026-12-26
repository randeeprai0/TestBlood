#!/usr/bin/env python3

import operator
import sys


class BloodError(Exception):
    pass


class Lexer:
    def __init__(self, source):
        self.source = source
        self.position = 0

    def tokenize(self):
        tokens = []
        while self.position < len(self.source):
            char = self.source[self.position]
            if char.isspace():
                self.position += 1
            elif char == "#":
                while self.position < len(self.source) and self.source[self.position] != "\n":
                    self.position += 1
            elif char in "(){}=+-*/%!<>,":
                symbols = ["==", "!=", "<=", ">="]
                pair = self.source[self.position:self.position + 2]
                if pair in symbols:
                    tokens.append(("SYMBOL", pair))
                    self.position += 2
                else:
                    tokens.append(("SYMBOL", char))
                    self.position += 1
            elif char == '"':
                self.position += 1
                start = self.position
                while self.position < len(self.source) and self.source[self.position] != '"':
                    self.position += 1
                if self.position >= len(self.source):
                    raise BloodError("unterminated string")
                tokens.append(("STRING", self.source[start:self.position]))
                self.position += 1
            elif char.isdigit():
                start = self.position
                while self.position < len(self.source) and self.source[self.position].isdigit():
                    self.position += 1
                tokens.append(("NUMBER", int(self.source[start:self.position])))
            elif char.isalpha() or char == "_":
                start = self.position
                while self.position < len(self.source):
                    if not (self.source[self.position].isalnum() or self.source[self.position] == "_"):
                        break
                    self.position += 1
                tokens.append(("IDENT", self.source[start:self.position]))
            else:
                raise BloodError("unexpected character: " + char)
        tokens.append(("EOF", None))
        return tokens


class Parser:
    def __init__(self, tokens):
        self.tokens = tokens
        self.position = 0

    def current(self):
        return self.tokens[self.position]

    def advance(self):
        token = self.current()
        self.position += 1
        return token

    def match(self, kind, value=None):
        token = self.current()
        if token[0] != kind:
            return False
        if value is not None and token[1] != value:
            return False
        self.advance()
        return True

    def expect(self, kind, value=None):
        if not self.match(kind, value):
            shown = value if value is not None else kind
            raise BloodError("expected " + str(shown))

    def parse(self):
        statements = []
        while self.current()[0] != "EOF":
            statements.append(self.statement())
        return statements

    def statement(self):
        if self.match("IDENT", "let"):
            name = self.advance()
            if name[0] != "IDENT":
                raise BloodError("expected variable name")
            self.expect("SYMBOL", "=")
            return ("let", name[1], self.expression())
        if self.match("IDENT", "print"):
            self.expect("SYMBOL", "(")
            value = self.expression()
            self.expect("SYMBOL", ")")
            return ("print", value)
        if self.match("IDENT", "if"):
            self.expect("SYMBOL", "(")
            condition = self.expression()
            self.expect("SYMBOL", ")")
            body = self.block()
            else_body = None
            if self.match("IDENT", "else"):
                else_body = self.block()
            return ("if", condition, body, else_body)
        if self.match("IDENT", "while"):
            self.expect("SYMBOL", "(")
            condition = self.expression()
            self.expect("SYMBOL", ")")
            return ("while", condition, self.block())
        if self.current()[0] == "IDENT":
            name = self.advance()[1]
            if self.match("SYMBOL", "="):
                return ("assign", name, self.expression())
            return ("expr", ("var", name))
        raise BloodError("unknown statement")

    def block(self):
        self.expect("SYMBOL", "{")
        statements = []
        while self.current()[0] != "EOF" and not self.match("SYMBOL", "}"):
            statements.append(self.statement())
        if self.position > 0 and self.tokens[self.position - 1][1] != "}":
            raise BloodError("expected }")
        return statements

    def expression(self):
        return self.comparison()

    def comparison(self):
        left = self.addition()
        while self.current()[1] in ("==", "!=", "<", ">", "<=", ">="):
            op = self.advance()[1]
            left = ("binary", op, left, self.addition())
        return left

    def addition(self):
        left = self.multiplication()
        while self.current()[1] in ("+", "-"):
            op = self.advance()[1]
            left = ("binary", op, left, self.multiplication())
        return left

    def multiplication(self):
        left = self.primary()
        while self.current()[1] in ("*", "/", "%"):
            op = self.advance()[1]
            left = ("binary", op, left, self.primary())
        return left

    def primary(self):
        token = self.current()
        if token[0] == "NUMBER":
            self.advance()
            return ("number", token[1])
        if token[0] == "STRING":
            self.advance()
            return ("string", token[1])
        if token[0] == "IDENT":
            self.advance()
            if token[1] == "true":
                return ("bool", True)
            if token[1] == "false":
                return ("bool", False)
            return ("var", token[1])
        if self.match("SYMBOL", "("):
            value = self.expression()
            self.expect("SYMBOL", ")")
            return value
        raise BloodError("expected a value")


class Interpreter:
    def __init__(self, output=None):
        self.variables = {}
        self.output = output if output is not None else sys.stdout

    def execute(self, statements):
        for statement in statements:
            self.execute_statement(statement)

    def execute_statement(self, statement):
        kind = statement[0]
        if kind == "let":
            self.variables[statement[1]] = self.evaluate(statement[2])
        elif kind == "assign":
            name = statement[1]
            if name not in self.variables:
                raise BloodError("undefined variable: " + name)
            self.variables[name] = self.evaluate(statement[2])
        elif kind == "print":
            print(self.evaluate(statement[1]), file=self.output)
        elif kind == "if":
            body = statement[2] if self.evaluate(statement[1]) else statement[3]
            if body is not None:
                self.execute(body)
        elif kind == "while":
            while self.evaluate(statement[1]):
                self.execute(statement[2])
        elif kind == "expr":
            self.evaluate(statement[1])

    def evaluate(self, expression):
        kind = expression[0]
        if kind in ("number", "string", "bool"):
            return expression[1]
        if kind == "var":
            name = expression[1]
            if name not in self.variables:
                raise BloodError("undefined variable: " + name)
            return self.variables[name]
        if kind == "binary":
            left = self.evaluate(expression[2])
            right = self.evaluate(expression[3])
            operations = {
                "+": operator.add,
                "-": operator.sub,
                "*": operator.mul,
                "/": lambda a, b: a // b if isinstance(a, int) and isinstance(b, int) else a / b,
                "%": operator.mod,
                "==": operator.eq,
                "!=": operator.ne,
                "<": operator.lt,
                ">": operator.gt,
                "<=": operator.le,
                ">=": operator.ge,
            }
            try:
                return operations[expression[1]](left, right)
            except ZeroDivisionError:
                raise BloodError("division by zero")
            except TypeError:
                raise BloodError("invalid operation: " + expression[1])
        raise BloodError("unknown expression")


def run(source, output=None):
    tokens = Lexer(source).tokenize()
    statements = Parser(tokens).parse()
    interpreter = Interpreter(output)
    interpreter.execute(statements)
    return interpreter


def repl():
    interpreter = Interpreter()
    print("Raktic 1.0")
    print("Type # comments to keep notes; Ctrl+C or Ctrl+D to exit.")
    buffer = ""
    while True:
        try:
            line = input("raktic> ")
            buffer = (buffer + "\n" + line).strip()
            if not buffer:
                continue
            tokens = Lexer(buffer).tokenize()
            statements = Parser(tokens).parse()
            interpreter.execute(statements)
            buffer = ""
        except EOFError:
            print()
            break
        except KeyboardInterrupt:
            print()
            buffer = ""
        except BloodError as error:
            print("Error:", error)
            buffer = ""


if __name__ == "__main__":
    if len(sys.argv) > 1:
        try:
            run(open(sys.argv[1], "r", encoding="utf-8").read())
        except OSError as error:
            print("Error:", error)
        except BloodError as error:
            print("Error:", error)
    else:
        repl()
