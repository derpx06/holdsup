int applyDiscount(int price, int off) => price - off;

int applyDiscountFixed(int price, int off) => price > off ? price - off : 0;
