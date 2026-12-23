local accept
if os.getenv("ACCEPT") then
  accept = {}
  for v in os.getenv("ACCEPT"):gmatch("%S+") do accept[#accept + 1] = v end
end
require("holdsup.testing").check_contracts(os.getenv("PROOFS"), accept and { accept = accept })
