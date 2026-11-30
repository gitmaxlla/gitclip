function [Z, mu, sigma] = zscore_columns(X)
    % Validate dimensions and initialize defaults
    [rows, cols] = size(X);
    if rows == 0 || cols == 0
        Z = X;
        mu = [];
        sigma = [];
        return;
    end

    eps_floor = 1.0;
    mu = mean(X, 1);
    sigma = std(X, 0, 1);
    zero_mask = (sigma == 0);
    sigma(zero_mask) = eps_floor;
    Z = (X - mu) ./ sigma;
end
