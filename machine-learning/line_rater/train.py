from dataclasses import dataclass

from textual import on
import torch
import torch.nn as nn

from collections import Counter
from ngram import NGram
from pathlib import Path

from rich.text import Text
from textual.app import App, ComposeResult
from textual.containers import Horizontal, VerticalScroll
from textual.widgets import Button, Static, Header, Footer


@dataclass
class EmbeddedSourceFile:
    filename: str
    lines: list[str]
    features: list[list[float]]


model = nn.Linear(in_features=6, out_features=1, bias=True)

optimizer = torch.optim.SGD(model.parameters(), lr=0.002)
loss_fn = nn.SmoothL1Loss(beta=0.5)


def train_step(x_values: list[float], label: float) -> float:
    model.train()
    x = torch.tensor(x_values, dtype=torch.float32)
    y = torch.tensor([label], dtype=torch.float32)

    optimizer.zero_grad()
    pred = model(x)
    loss = loss_fn(pred, y)
    loss.backward()
    optimizer.step()

    return loss.item()


def get_weights() -> list[float]:
    return model.weight.detach().flatten().tolist()


def save_weights():
    with open("weights.prod", "a") as f:
        f.write(str(get_weights()) + "\n")


def predict_score(x_values: list[float]) -> float:
    model.eval()
    with torch.no_grad():
        x = torch.tensor(x_values, dtype=torch.float32)
        return model(x).item()


def extract_features(lines: list[str]):
    x = []
    top_chars = {}

    for idx, line in enumerate(lines):
        top_chars[idx] = None
        nonspace_line = "".join(line.split())
        if nonspace_line:
            c = Counter(nonspace_line)
            top_ch, top_ch_count = c.most_common(1)[0]
            top_chars[idx] = {"ch": top_ch, "ratio": top_ch_count / len(nonspace_line)}

    for curr_idx in range(len(lines)):
        curr = lines[curr_idx]

        len_capped_norm: float = min(150.0, len(curr)) / 150.0
        unique_non_alphanum_chars_capped_norm = (
            min(10, len(dict.fromkeys("".join(ch for ch in curr if not ch.isalnum()))))
            / 10.0
        )

        nonspace_top_char_inter_ratio: float = 0.0
        if top_chars[curr_idx]:
            nonspace_top_char_inter_ratio = top_chars[curr_idx]["ratio"]

        nonspace_top_char_outer_ratio: float = 0.0
        top_char_matches: int = 0

        non_alphanum_chars_ratio: float = 0.0
        if len(curr):
            non_alphanum_chars_ratio = sum(1 for ch in curr if not ch.isalnum()) / len(
                curr
            )

        dist_weighted_fuzz_similarity: float = 0.0
        dist_acc = 0

        for idx, line in enumerate(lines):
            if curr_idx == idx:
                continue

            if (top_chars[curr_idx] and top_chars[idx]) and (
                top_chars[curr_idx]["ch"] == top_chars[idx]["ch"]
            ):
                top_char_matches += 1

            dist = abs(curr_idx - idx) / len(lines)
            dist_acc += dist
            similarity = NGram.compare(curr, line, N=2)
            dist_weighted_fuzz_similarity += (1 - dist) * similarity

        if len(lines):
            dist_weighted_fuzz_similarity /= dist_acc
            nonspace_top_char_outer_ratio = top_char_matches / len(lines)

        x.append(
            [
                nonspace_top_char_inter_ratio,
                nonspace_top_char_outer_ratio,
                non_alphanum_chars_ratio,
                unique_non_alphanum_chars_capped_norm,
                dist_weighted_fuzz_similarity,
                len_capped_norm,
            ]
        )

    return x


def load_dataset(dir="./dataset") -> list[EmbeddedSourceFile]:
    dataset = []

    ignore = ["manifest.json", "desc.txt"]
    for p in sorted(Path(dir).iterdir()):
        if not p.is_file():
            continue
        if p.name in ignore:
            print(f"... ignoring {p.name}")
            continue
        print(f"--> processing {p.name}")

        content = p.read_text(encoding="utf-8")
        lines = content.split("\n")
        feat = extract_features(lines)

        dataset.append(EmbeddedSourceFile(p.name, lines, feat))

    print("<-- dataset ready")
    return dataset


class LineRater(App):
    def __init__(self, sources: list[EmbeddedSourceFile]):
        super().__init__()
        self.sources = sources
        self.mode = "train"

        self.file_idx = 0
        self.line_idx = 0
        self.loss = None

    def compose(self) -> ComposeResult:
        with VerticalScroll(id="scroll"):
            yield Static(id="lines")
        with Horizontal():
            for score in (-2, -1, 0, 1, 2):
                yield Button(str(score), id=f"scr_{score}_btn")
            yield Button("v", id="down")
            yield Button("<", id="prev")
            yield Button(">", id="next")
            yield Button("Save weights", id="save_weights")

    def on_mount(self) -> None:
        self._refresh()

    def _curr_file(self) -> EmbeddedSourceFile:
        return self.sources[self.file_idx]

    def _curr_line(self) -> str:
        return self.sources[self.file_idx].lines[self.line_idx]

    def _curr_line_feat(self) -> list[float]:
        return self.sources[self.file_idx].features[self.line_idx]

    def _importance_style(self, score: float, is_current: bool) -> str:
        high = 2

        score_norm = score / (high)

        r = 0
        g = 0

        if is_current or score_norm == 0:
            return ""

        if score_norm > 0:
            g = int(50 + 205 * score_norm)
        else:
            r = int(50 + 205 * -score_norm)

        return f"white on #{r:02x}{g:02x}00".strip()

    @on(Button.Pressed)
    def on_button_pressed(self, event: Button.Pressed) -> None:
        btn_id = event.button.id or ""
        if btn_id.startswith("scr_"):
            label = float(btn_id.split("_")[1])

            source = self._curr_file()

            self.loss = train_step(self._curr_line_feat(), label)

            self.line_idx += 1
            if self.line_idx >= len(source.lines):
                self.file_idx = (self.file_idx + 1) % len(self.sources)
                self.line_idx = 0

        match event.button.id:
            case "save_weights":
                save_weights()
            case "prev":
                self.line_idx = 0
                if self.file_idx == 0:
                    self.file_idx = len(self.sources) - 1
                else:
                    self.file_idx = (self.file_idx - 1) % len(self.sources)
            case "next":
                self.line_idx = 0
                self.file_idx = (self.file_idx + 1) % len(self.sources)
            case "down":
                if self.line_idx != len(self._curr_file().lines) - 1:
                    self.line_idx += 1

        self._refresh()

    def _refresh(self) -> None:
        ctx = self._curr_file()
        out = Text()
        out.append(
            f"weights: {get_weights()}\nloss: {self.loss}\n\n> {ctx.filename}\n\n"
        )

        scores = []
        for i in range(len(ctx.lines)):
            scores.append(predict_score(ctx.features[i]))

        start = 0
        max_sum = float("-inf")
        for i in range(len(ctx.lines) - 5):
            wind_sum = sum(scores[i : i + 5])
            penalty = 1 + sum(
                [1 if score < 0 else 0 for score in scores[i : i + 5] if score < 0]
            )
            if wind_sum > 0:
                wind_sum /= penalty
            if wind_sum > max_sum:
                start = i
                max_sum = wind_sum

        for i in range(len(ctx.lines)):
            score = scores[i]
            style = self._importance_style(score, i == self.line_idx)
            prefix = "  "
            if i >= start and i < start + 5:
                prefix = "| "
            if i == self.line_idx:
                prefix += "--> "
            out.append(f"{prefix}{ctx.lines[i]}\n", style=style)

        self.query_one("#lines", Static).update(out)


if __name__ == "__main__":
    dataset = load_dataset()
    LineRater(dataset).run()
    print("exited successfully")
