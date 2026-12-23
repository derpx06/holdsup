module BankProof where

import Bank
import Holdsup

contracts :: [Contract]
contracts =
  [ contract "spend" $ do
      balance <- input "balance" (int 0 100)
      amount <- input "amount" (int 0 100)
      requires "enough money" (amount < balance)
      requires "not enough money" (amount > balance)
      let result = spend balance amount
      returns result
      ensures "never in debt" (result >= 0)
  ]
