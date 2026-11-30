from random import weibullvariate

from model import RaterModel
from data import Dataset, EmbeddedSourceFile
from rich.text import Text
from textual import on
from textual.app import App, ComposeResult
from textual.binding import Binding
from textual.containers import Horizontal, VerticalScroll
from textual.widgets import Button, Footer, Header, Static


def save_weights(rater: RaterModel):
    with open("weights.history", "a") as f:
        f.write(str(rater.get_weights()) + "\n")

    with open("weights.prod", "w") as f:
        f.write(str(rater.get_weights()))


class LineRater(App):
    ENABLE_COMMAND_PALETTE = False
    ALLOW_IN_APP_CSS_RELOAD = False

    CSS = """
    Screen {
        background: black;
    }

    VerticalScroll {
        scrollbar-color: gray;
        scrollbar-color-hover: gray;
        scrollbar-color-active: white;
    }

    Header {
        background: black;
    }

    Footer {
        background: black;
    }

    Screen > .screen--selection {
        background: gray;
    }
    """

    BINDINGS = [
        ("up, k", "up", "↑"),
        ("down, j", "down", "↓"),
        ("left, l", "next", "next"),
        ("right, h", "prev", "prev"),
        ("u", "uninteresting", "(-1)"),
        ("n", "neutral", "( 0)"),
        ("i", "interesting", "( 1)"),
        ("m", "mode", "mode"),
        ("e", "save", "export"),
        ("q", "exit", "exit"),
    ]

    def __init__(self, train: Dataset, test: Dataset):
        super().__init__()
        self.train = train
        self.test = test

        self.dts = self.train
        self.mode = "train"

        self.file_idx = 0
        self.line_idx = 0
        self.loss = None

        self.scores = []
        self.max_start = -1

        self.rater = RaterModel()

        self._update_header()

    def _update_header(self):
        self.title = f"{self._curr_file().filename} ({self.mode})"

    def compose(self) -> ComposeResult:
        yield Header()

        with VerticalScroll(id="scroll"):
            yield Static(id="lines")

        yield Footer()

    def on_mount(self) -> None:
        self._refresh()

    def _curr_file(self) -> EmbeddedSourceFile:
        return self.dts.dataset[self.file_idx]

    def _curr_line(self) -> str:
        return self.dts.dataset[self.file_idx].lines[self.line_idx]

    def _curr_line_feat(self) -> list[float]:
        return self.dts.dataset[self.file_idx].features[self.line_idx]

    def _importance_style(self, score: float, is_current: bool) -> str:
        score_max = 1
        score_norm = score / score_max

        r = 0
        g = 0

        if is_current or score_norm == 0:
            return ""

        if score_norm > 0:
            g = int(50 + min(205, 205 * score_norm))
        else:
            r = int(50 + min(205, 205 * -score_norm))

        return f"white on #{r:02x}{g:02x}00".strip()

    def action_save(self):
        save_weights(self.rater)
        self.notify("Weights exported successfully")

    def action_mode(self):
        if self.mode == "test":
            self.mode = "train"
            self.dts = self.train
            self.line_idx = 0
            self.file_idx = 0
            self.scores = []
            self.max_start = -1
            self._refresh(True)
            self._update_header()
        else:
            self.mode = "test"
            self.dts = self.test
            self.line_idx = 0
            self.file_idx = 0
            self.scores = []
            self.max_start = -1
            self._refresh(True)
            self._update_header()

    def action_neutral(self):
        if self.mode == "train":
            self.loss = self.rater.train_step(self._curr_line_feat(), 0)
            self.action_down()
            self._refresh(True)

    def action_uninteresting(self):
        if self.mode == "train":
            self.loss = self.rater.train_step(self._curr_line_feat(), -1)
            self.action_down()
            self._refresh(True)

    def action_interesting(self):
        if self.mode == "train":
            self.loss = self.rater.train_step(self._curr_line_feat(), 1)
            self.action_down()
            self._refresh(True)

    def action_up(self):
        if self.line_idx != 0:
            self.line_idx -= 1
        self._refresh()

    def action_down(self):
        if self.line_idx != len(self._curr_file().lines) - 1:
            self.line_idx += 1
        self._refresh()

    def action_next(self):
        self.line_idx = 0
        self.file_idx = (self.file_idx + 1) % len(self.dts.dataset)
        self._update_header()
        self._refresh()

    def action_exit(self):
        self.exit()

    def action_prev(self):
        self.line_idx = 0
        if self.file_idx == 0:
            self.file_idx = len(self.dts.dataset) - 1
        else:
            self.file_idx = (self.file_idx - 1) % len(self.dts.dataset)
        self._update_header()
        self._refresh()

    def _refresh(self, inference=False) -> None:
        ctx = self._curr_file()
        out = Text()
        out.append(
            f"\n  L: {self.rater.loss}\n  {', '.join([f'{w:.2f}' for w in self.rater.get_weights()])}\n\n"
        )

        if inference:
            self.scores = []
            for i in range(len(ctx.lines)):
                self.scores.append(self.rater.predict_score(ctx.features[i]))

            self.max_start = 0
            max_sum = float("-inf")
            for i in range(len(ctx.lines) - 5):
                wind_sum = sum(self.scores[i : i + 5])
                penalty = 1 + sum(
                    [
                        1 if score < 0 else 0
                        for score in self.scores[i : i + 5]
                        if score < 0
                    ]
                )
                if wind_sum > 0:
                    wind_sum /= penalty
                if wind_sum > max_sum:
                    self.max_start = i
                    max_sum = wind_sum

        for i in range(len(ctx.lines)):
            style = ""
            prefix = "  "

            selected = i == self.line_idx
            if selected:
                style = "black on white"

            if self.scores and self.max_start != -1:
                score = self.scores[i]
                style = self._importance_style(score, selected)
                if i >= self.max_start and i < self.max_start + 5:
                    prefix = "| "

            if i == self.line_idx:
                prefix += "-> "

            out.append(f"{prefix}{ctx.lines[i]}\n", style=style)

        self.query_one("#lines", Static).update(out)


if __name__ == "__main__":
    train = Dataset("./dataset/train")
    test = Dataset("./dataset/test")
    input("press enter to continue...")

    LineRater(train, test).run()

    print("exited successfully")
