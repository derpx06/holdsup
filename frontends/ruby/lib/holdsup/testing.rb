# frozen_string_literal: true

require "json"
require "open3"

# Runs contracts as tests of Minitest or RSpec. Each rule is a test of its own:
#
#   class ContractsTest < Minitest::Test       RSpec.describe "contracts" do
#     extend Holdsup::Testing                    extend Holdsup::Testing
#     check_contracts "lib"                      check_contracts "lib"
#   end                                        end
module Holdsup
  module Testing
    # Checks the proof files in these files and folders, or in the whole project.
    #
    # A test that passes is no proof. holdsup can only run Ruby code on many inputs, which it calls TESTED. `accept` says which
    # verdicts besides PROVEN pass: BOUNDED, TESTED or UNKNOWN.
    #
    # It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says.
    #
    # RSpec's `--only-failures` leaves out what passed before, also when the code has changed since. Nothing here can prevent that.
    def check_contracts(*paths, accept: ["TESTED"])
      rules = begin
        Testing.run(paths, accept)
      rescue RuntimeError => e
        [["holdsup", false, e.message]]
      end
      rules.each do |id, ok, message|
        check = proc { respond_to?(:assert) ? assert(ok, message) : (ok or raise message) }
        next it(id, &check) if respond_to?(:it)

        name = "test_#{id}"
        name += "'" while method_defined?(name) # Two rules can have the same id.
        define_method(name, &check)
      end
    end

    # The id of each rule, whether it passes, and what to say about it.
    def self.run(paths, accept)
      bin = ENV["HOLDSUP_BIN"].to_s.empty? ? "holdsup" : ENV["HOLDSUP_BIN"]
      args = [*accept].flat_map { |v| ["--accept", v.to_s] } + paths.flatten.map { |p| p.to_s.sub(/\A-/, "./-") }
      begin
        out, err, = Open3.capture3({ "HOLDSUP_RUBY" => RbConfig.ruby }, bin, "check", "--json", "--language", "ruby", *args, stdin_data: "")
      rescue SystemCallError => e
        raise "holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n#{e.message}"
      end
      report = begin
        JSON.parse(out.force_encoding("UTF-8"))
      rescue JSON::ParserError
        nil
      end
      raise "holdsup stopped without a result: #{err.strip}" unless report.is_a?(Hash)
      raise "this version of holdsup prints results that this package can't read" if report["schema"] != 1

      errors = report["errors"].map { |e| "#{e["file"]}:#{e["line"]}: #{e["message"]}" }
      raise errors.join("\n") if errors.any?
      raise "holdsup found no contracts" if report["results"].empty?

      report["results"].map { |r| [r["id"], r["ok"] == true, r["message"]] }
    end
  end
end
