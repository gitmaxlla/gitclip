from typing import cast

import torch
from torch import nn


class RaterModel:
    def __init__(self):
        self.model = nn.Linear(in_features=9, out_features=1, bias=True)
        self.optimizer = torch.optim.SGD(self.model.parameters(), lr=0.05)
        self.loss_fn = nn.SmoothL1Loss(beta=0.5)
        self.loss: torch.Tensor | None = None

    def train_step(self, x_values: list[float], label: float) -> float:
        self.model.train()
        x = torch.tensor(x_values, dtype=torch.float32)
        y = torch.tensor([label], dtype=torch.float32)

        self.optimizer.zero_grad()
        pred = self.model(x)

        self.loss = self.loss_fn(pred, y)
        self.loss = cast(torch.Tensor, self.loss)
        self.loss.backward()

        self.optimizer.step()

        return self.loss.item()

    def predict_score(self, X: list[float]) -> float:
        self.model.eval()
        with torch.no_grad():
            X_ = torch.tensor(X, dtype=torch.float32)
            return self.model(X_).item()

    def get_weights(self) -> list[float]:
        return self.model.weight.detach().flatten().tolist()
