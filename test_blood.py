import io
import unittest

from blood import BloodError, Lexer, Parser, run


class BloodTests(unittest.TestCase):
    def test_example(self):
        output = io.StringIO()
        with open("example.blood", "r", encoding="utf-8") as source:
            run(source.read(), output)
        self.assertEqual(output.getvalue(), "5\n4\n3\n2\n1\nDone\n")

    def test_assignment(self):
        output = io.StringIO()
        run('let x = 2\nx = x * 3\nprint(x)', output)
        self.assertEqual(output.getvalue(), "6\n")

    def test_undefined_variable(self):
        with self.assertRaises(BloodError):
            run("print(missing)")

    def test_unterminated_string(self):
        with self.assertRaises(BloodError):
            Lexer('"oops').tokenize()

    def test_comparison(self):
        output = io.StringIO()
        run('if (10 >= 10) { print("yes") }', output)
        self.assertEqual(output.getvalue(), "yes\n")


if __name__ == "__main__":
    unittest.main()
