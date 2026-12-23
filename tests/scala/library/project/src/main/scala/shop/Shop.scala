package shop

def inShop(price: Int, off: Int): Int = math.max(0, price - off)
