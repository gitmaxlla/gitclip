from typing import cast

import torch
from torch import nn

from abc import ABC, abstractmethod

from torch.types import Number


class RaterModel(ABC):
    @abstractmethod
    def train_step(self, X: dict[str, float], label: float):
        pass

    @abstractmethod
    def predict_score(self, X: dict[str, float]) -> float:
        pass

    @abstractmethod
    def get_weights(self) -> list[float]:
        pass

    @abstractmethod
    def set_weights(self, weights: list[float]) -> None:
        pass

    @abstractmethod
    def get_biases(self) -> list[float]:
        pass

    @abstractmethod
    def set_biases(self, biases: list[float]) -> None:
        pass

    @abstractmethod
    def get_loss(self) -> Number | None:
        pass

    @abstractmethod
    def trainable(self) -> bool:
        pass


class LinearRaterModel(RaterModel):
    def __init__(self):
        self.model = nn.Linear(in_features=10, out_features=1, bias=True)
        self.optimizer = torch.optim.SGD(self.model.parameters(), lr=0.05)
        self.loss_fn = nn.SmoothL1Loss(beta=0.5)
        self.loss: torch.Tensor | None = None

    def _pick_feat(self, X: dict[str, float]) -> list[float]:
        return [
            X["nonspace_top_char_inter_ratio"],
            X["nonspace_top_char_outer_ratio"],
            X["non_alphanum_chars_ratio"],
            X["unique_non_alphanum_chars_capped_norm"],
            X["average_fuzz_similarity_n2"],
            X["average_fuzz_similarity_n5"],
            X["len_capped_norm"],
            X["len_capped_norm_uniqueness"],
            X["whitespace_ratio"],
            X["first_nonwhitespace_repeats_capped"],
        ]

    def train_step(self, X: dict[str, float], label: float):
        self.model.train()
        x = torch.tensor(self._pick_feat(X), dtype=torch.float32)
        y = torch.tensor([label], dtype=torch.float32)

        self.optimizer.zero_grad()
        pred = self.model(x)

        self.loss = self.loss_fn(pred, y)
        self.loss = cast(torch.Tensor, self.loss)
        self.loss.backward()

        self.optimizer.step()

    def predict_score(self, X: dict[str, float]) -> float:
        self.model.eval()
        with torch.no_grad():
            X_ = torch.tensor(self._pick_feat(X), dtype=torch.float32)
            return self.model(X_).item()

    def get_weights(self) -> list[float]:
        return self.model.weight.detach().flatten().tolist()

    def set_biases(self, biases: list[float]) -> None:
        with torch.no_grad():
            self.model.bias.copy_(
                torch.tensor(
                    biases,
                    dtype=self.model.weight.dtype,
                    device=self.model.weight.device,
                ).view(self.model.out_features)
            )

    def get_biases(self) -> list[float]:
        return self.model.bias.detach().cpu().flatten().tolist()

    def set_weights(self, weights: list[float]) -> None:
        with torch.no_grad():
            self.model.weight.copy_(
                torch.tensor(
                    weights,
                    dtype=self.model.weight.dtype,
                    device=self.model.weight.device,
                ).view(self.model.out_features, self.model.in_features)
            )

    def get_loss(self) -> Number | None:
        if self.loss:
            return self.loss.item()

    def trainable(self) -> bool:
        return True


class MinimalisticRaterModel(RaterModel):
    def __init__(self):
        self.model = nn.Linear(in_features=9, out_features=1, bias=True)
        self.optimizer = torch.optim.SGD(self.model.parameters(), lr=0.05)
        self.loss_fn = nn.SmoothL1Loss(beta=0.5)
        self.loss: torch.Tensor | None = None

    def train_step(self, X: dict[str, float], label: float):
        pass

    def predict_score(self, X: dict[str, float]) -> float:
        return (
            X["non_alphanum_chars_ratio"]
            + (1 - X["average_fuzz_similarity_n2"])
            + X["len_capped_norm"]
        ) / 3.0

    def set_biases(self, biases) -> None:
        return

    def get_biases(self) -> list[float]:
        return []

    def set_weights(self, weights) -> None:
        return

    def get_weights(self) -> list[float]:
        return []

    def get_loss(self) -> Number | None:
        return None

    def trainable(self) -> bool:
        return False
