from collections import Counter
from dataclasses import dataclass
from pathlib import Path

from ngram import NGram


@dataclass
class EmbeddedSourceFile:
    filename: str
    lines: list[str]
    features: list[dict[str, float]]


class Dataset:
    def __init__(self, dir="./dataset/"):
        print(f"dataset {dir.split('/')[-1]}")
        self.dataset: list[EmbeddedSourceFile] = []

        ignore = []
        for p in sorted(Path(dir).iterdir()):
            if not p.is_file():
                continue
            if p.name in ignore:
                print(f"... ignoring {p.name}")
                continue
            print(f"--> processing {p.name}")

            content = p.read_text(encoding="utf-8")
            lines = content.split("\n")
            feat = self._extract_features(lines)

            self.dataset.append(EmbeddedSourceFile(p.name, lines, feat))

        print("<-- dataset ready\n")

    def get_n_feat(self) -> int:
        return len(self.dataset[0].features[0])

    def _extract_features(self, lines: list[str]):
        x = []
        top_chars = {}
        avg_line_len_capped = 0

        if len(lines) == 0:
            return x

        for idx, line in enumerate(lines):
            top_chars[idx] = None
            nonspace_line = "".join(line.split())
            if nonspace_line:
                c = Counter(nonspace_line)
                top_ch, top_ch_count = c.most_common(1)[0]
                top_chars[idx] = {
                    "ch": top_ch,
                    "ratio": top_ch_count / len(nonspace_line),
                }

            avg_line_len_capped += min(150.0, len(line))
        avg_line_len_capped /= len(lines)

        ngram_fuzz_cache = {"n2": {}, "n3": {}, "n5": {}}

        def get_ngram_fuzz(degree: int, a: str, b: str):
            n = f"n{degree}"
            if not n in ngram_fuzz_cache:
                raise ValueError("unused ngram degree leaked in")

            key = frozenset({a, b})

            if key not in ngram_fuzz_cache[n]:
                # NGram pads with $ by default which might confuse
                # the model on some inputs, worth considering
                ngram_fuzz_cache[n][key] = NGram.compare(a, b, N=degree)
            return ngram_fuzz_cache[n][key]

        for curr_idx in range(len(lines)):
            curr = lines[curr_idx]

            len_capped: float = min(150.0, len(curr))
            len_capped_norm: float = len_capped / 150.0

            unique_non_alphanum_chars_capped_norm = (
                min(
                    10,
                    len(dict.fromkeys("".join(ch for ch in curr if not ch.isalnum()))),
                )
                / 10.0
            )

            nonspace_top_char_inter_ratio: float = 0.0
            if top_chars[curr_idx]:
                nonspace_top_char_inter_ratio = top_chars[curr_idx]["ratio"]

            nonspace_top_char_outer_ratio: float = 0.0
            top_char_matches: int = 0

            whitespace_ratio = 0.0
            leading_whitespace_ratio = 0.0
            first_nonwhitespace_repeats_capped = 0.0

            non_alphanum_chars_ratio: float = 0.0
            if len(curr):
                whitespace_ratio = max(0, len(curr.split()) - 1) / len(curr)
                leading_whitespace_ratio = 1 - (len(curr.lstrip()) / len(curr))

                non_alphanum_chars_ratio = sum(
                    1 for ch in curr if not ch.isalnum()
                ) / len(curr)

                curr_lstrip = curr.lstrip()

                if curr_lstrip:
                    first_nonwhitespace = curr_lstrip[0]
                    f_nws_repeats = 0

                    for char in curr_lstrip[1:]:
                        if char == first_nonwhitespace:
                            f_nws_repeats += 1

                    first_nonwhitespace_repeats_capped = min(f_nws_repeats, 7) / 7

            average_fuzz_similarity_n2: float = 0.0
            neighbor_fuzz_similarity_n3: float = 0.0
            average_fuzz_similarity_n5: float = 0.0

            for idx, line in enumerate(lines):
                if curr_idx == idx:
                    continue

                if (top_chars[curr_idx] and top_chars[idx]) and (
                    top_chars[curr_idx]["ch"] == top_chars[idx]["ch"]
                ):
                    top_char_matches += 1

                similarity_n2 = get_ngram_fuzz(2, curr, line)
                average_fuzz_similarity_n2 += similarity_n2

                similarity_n5 = get_ngram_fuzz(5, curr, line)
                average_fuzz_similarity_n5 += similarity_n5

            similarity_n3_prev = 0
            if curr_idx != 0:
                similarity_n3_prev = get_ngram_fuzz(3, curr, lines[curr_idx - 1])
            similarity_n3_next = 0
            if curr_idx != len(lines) - 1:
                similarity_n3_next = get_ngram_fuzz(3, curr, lines[curr_idx + 1])

            neighbor_fuzz_similarity_n3 = (similarity_n3_prev + similarity_n3_next) / 2

            average_fuzz_similarity_n2 /= len(lines)
            average_fuzz_similarity_n5 /= len(lines)
            nonspace_top_char_outer_ratio = top_char_matches / len(lines)

            len_slack_l = max(0.01, avg_line_len_capped)
            len_slack_r = max(0.01, 150.0 - avg_line_len_capped)

            len_capped_norm_uniqueness = 0.0
            if len_capped > avg_line_len_capped:
                len_capped_norm_uniqueness = len_capped / len_slack_r
            else:
                len_capped_norm_uniqueness = len_capped / len_slack_l

            x.append(
                {
                    "nonspace_top_char_inter_ratio": nonspace_top_char_inter_ratio,
                    "nonspace_top_char_outer_ratio": nonspace_top_char_outer_ratio,
                    "non_alphanum_chars_ratio": non_alphanum_chars_ratio,
                    "unique_non_alphanum_chars_capped_norm": unique_non_alphanum_chars_capped_norm,
                    "average_fuzz_similarity_n2": average_fuzz_similarity_n2,
                    "average_fuzz_similarity_n5": average_fuzz_similarity_n5,
                    "len_capped_norm": len_capped_norm,
                    "len_capped_norm_uniqueness": len_capped_norm_uniqueness,
                    "neighbor_fuzz_similarity_n3": neighbor_fuzz_similarity_n3,
                    "whitespace_ratio": whitespace_ratio,
                    "leading_whitespace_ratio": leading_whitespace_ratio,
                    "first_nonwhitespace_repeats_capped": first_nonwhitespace_repeats_capped,
                }
            )

        return x
