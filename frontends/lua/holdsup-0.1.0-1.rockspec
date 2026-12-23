package = "holdsup"
version = "0.1.0-1"
source = { url = "https://luarocks.org/holdsup-0.1.0-1.tar.gz" }
description = { summary = "Say what your code must do, and see the input that breaks it.", license = "Apache-2.0" }
dependencies = { "lua >= 5.1" }
build = { type = "builtin", modules = { holdsup = "holdsup.lua", ["holdsup.json"] = "json.lua", ["holdsup.testing"] = "testing.lua" } }
