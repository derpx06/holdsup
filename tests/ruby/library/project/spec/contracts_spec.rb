require "holdsup/testing"

RSpec.describe "contracts" do
  extend Holdsup::Testing
  options = ENV["ACCEPT"] ? { accept: ENV["ACCEPT"].split } : {}
  check_contracts(ENV.fetch("PROOFS"), **options)
end
