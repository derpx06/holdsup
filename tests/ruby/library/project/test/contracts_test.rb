require "minitest/autorun"
require "holdsup/testing"

class ContractsTest < Minitest::Test
  extend Holdsup::Testing
  options = ENV["ACCEPT"] ? { accept: ENV["ACCEPT"].split } : {}
  check_contracts(ENV.fetch("PROOFS"), **options)
end
