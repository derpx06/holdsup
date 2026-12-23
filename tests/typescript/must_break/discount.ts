export function applyDiscount(price: number, off: number): number {
  return price - off;
}

export function applyDiscountFixed(price: number, off: number): number {
  return Math.max(0, price - off);
}

export async function fetchDiscount(price: number): Promise<number> {
  return price;
}
