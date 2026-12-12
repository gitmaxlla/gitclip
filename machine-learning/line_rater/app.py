from data import Dataset, EmbeddedSourceFile
from model import LinearRaterModel, RaterModel, MinimalisticRaterModel
from rich.text import Text
from textual.app import App, ComposeResult
from textual.containers import VerticalScroll
from textual.widgets import Footer, Header, Static
from pathlib import Path

import ast


def load_model(rater: RaterModel):
    prod_ws = Path("weights.prod").read_text(encoding="utf-8").split("\n")

    for weights in prod_ws:
        if ">" not in weights:
            continue

        parts = weights.split(">")
        model = parts[0]

        if model == type(rater).__name__:
            w = [float(x) for x in ast.literal_eval(parts[1])]
            b = [float(x) for x in ast.literal_eval(parts[2])]

            rater.set_weights(w)
            rater.set_biases(b)


def get_save_line(rater: RaterModel):
    return (
        type(rater).__name__
        + ">"
        + str(rater.get_weights())
        + ">"
        + str(rater.get_biases())
        + "\n"
    )


def save_model(rater: RaterModel):
    if not rater.trainable():
        return

    with open("weights.history", "a") as f:
        f.write(get_save_line(rater))

    script_dir = Path(__file__).resolve().parent
    wp_path = script_dir / "weights.prod"

    prod_ws = wp_path.read_text(encoding="utf-8").split("\n")
    export = []

    found = False
    for weights in prod_ws:
        if ">" not in weights:
            continue

        model = weights.split(">")[0]
        if model == type(rater).__name__:
            found = True
            export.append(get_save_line(rater))
        else:
            export.append(weights)

    if not found:
        export.append(get_save_line(rater))

    wp_path.write_text("\n".join(export), encoding="utf-8")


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
        ("t", "mode", "mode"),
        ("m", "model", "model"),
        ("w", "window", "window"),
        ("s", "save", "export"),
        ("o", "load", "load"),
        ("q", "exit", "exit"),
    ]

    def __init__(self, train: Dataset, test: Dataset, models: list[RaterModel]):
        super().__init__()
        self.train = train
        self.test = test

        self.window_idx = 0
        self.windows = [1, 2, 3, 5, 7, 10]

        self.dts = self.train
        self.mode = "train"

        self.file_idx = 0
        self.line_idx = 0

        self.scores = []
        self.max_start = -1

        self.raters = models
        self.rater_idx = 0
        self.rater = self.raters[self.rater_idx]

        self._update_header()

    def _update_header(self):
        self.title = f"{self._curr_file().filename} ({self.mode})"
        self.sub_title = type(self.rater).__name__

    def compose(self) -> ComposeResult:
        yield Header()

        with VerticalScroll(id="scroll"):
            yield Static(id="lines")

        yield Footer()

    def on_mount(self) -> None:
        self._refresh(True)

    def _curr_file(self) -> EmbeddedSourceFile:
        return self.dts.dataset[self.file_idx]

    def _curr_line(self) -> str:
        return self.dts.dataset[self.file_idx].lines[self.line_idx]

    def _curr_line_feat(self) -> dict[str, float]:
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

    def action_window(self):
        self.window_idx = (self.window_idx + 1) % len(self.windows)
        self.notify(f"Set window size to {self.windows[self.window_idx]}")
        self._refresh(True)

    def action_save(self):
        if not self.rater.trainable():
            self.notify("Model is not trainable, nothing to export")
            return

        save_model(self.rater)
        self.notify("Checkpoint set successfully")

    def action_load(self):
        if not self.rater.trainable():
            self.notify("Model is not trainable, nothing to load")
            return

        load_model(self.rater)
        self._refresh(True)
        self.notify("Checkpoint loaded successfully")

    def action_model(self):
        self.rater_idx = (self.rater_idx + 1) % len(self.raters)
        self.rater = self.raters[self.rater_idx]
        self.scores = []
        self.max_start = -1
        self._refresh(True)
        self._update_header()

        self.notify(f"Model {type(self.rater).__name__} selected")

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

        self.notify(f"Switched to {self.mode} mode")

    def action_neutral(self):
        if not self.rater.trainable():
            self.notify("This model is not trainable")
            return

        if self.mode == "train":
            self.rater.train_step(self._curr_line_feat(), 0)
            self.action_down()
            self._refresh(True)
        else:
            self.notify("Cannot train in test mode")

    def action_uninteresting(self):
        if not self.rater.trainable():
            self.notify("This model is not trainable")
            return

        if self.mode == "train":
            self.rater.train_step(self._curr_line_feat(), -1)
            self.action_down()
            self._refresh(True)
        else:
            self.notify("Cannot train in test mode")

    def action_interesting(self):
        if not self.rater.trainable():
            self.notify("This model is not trainable")
            return

        if self.mode == "train":
            self.rater.train_step(self._curr_line_feat(), 1)
            self.action_down()
            self._refresh(True)
        else:
            self.notify("Cannot train in test mode")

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
        self._refresh(True)

    def action_exit(self):
        self.exit()

    def action_prev(self):
        self.line_idx = 0
        if self.file_idx == 0:
            self.file_idx = len(self.dts.dataset) - 1
        else:
            self.file_idx = (self.file_idx - 1) % len(self.dts.dataset)
        self._update_header()
        self._refresh(True)

    def _refresh(self, inference=False) -> None:
        ctx = self._curr_file()
        out = Text()
        out.append(
            f"\n  L: {self.rater.get_loss()}\n  {', '.join([f'{w:.2f}' for w in self.rater.get_weights()])}\n\n"
        )

        window_size = self.windows[self.window_idx]

        if inference:
            self.scores = []
            for i in range(len(ctx.lines)):
                self.scores.append(self.rater.predict_score(ctx.features[i]))
            if len(self.scores) < window_size + 2:
                return

            wind_sum = sum(self.scores[:window_size])
            max_sum = wind_sum
            self.max_start = 0

            for i in range(1, len(ctx.lines) - window_size + 1):
                wind_sum += self.scores[i + window_size - 1] - self.scores[i - 1]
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
                if i >= self.max_start and i < self.max_start + window_size:
                    prefix = "| "

            if i == self.line_idx:
                prefix += "-> "

            out.append(f"{prefix}{ctx.lines[i]}\n", style=style)

        self.query_one("#lines", Static).update(out)


if __name__ == "__main__":
    train = Dataset("./dataset/train")
    test = Dataset("./dataset/test")
    input("press enter to continue...")

    LineRater(train, test, models=[LinearRaterModel(), MinimalisticRaterModel()]).run()
