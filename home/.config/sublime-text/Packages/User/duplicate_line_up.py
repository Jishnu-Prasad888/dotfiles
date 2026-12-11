import sublime
import sublime_plugin


class DuplicateLineUpCommand(sublime_plugin.TextCommand):
    """Duplicate the current line(s), leaving the cursor on the upper copy (VS Code Shift+Alt+Up)."""

    def run(self, edit):
        view = self.view
        sizes = [view.full_line(r).size() for r in view.sel()]
        view.run_command("duplicate_line")
        moved = list(view.sel())
        if len(moved) != len(sizes):
            return
        view.sel().clear()
        view.sel().add_all([sublime.Region(r.a - n, r.b - n) for r, n in zip(moved, sizes)])
