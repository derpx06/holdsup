package shop

fun inShop(price: Int, off: Int): Int = maxOf(0, price - off)
