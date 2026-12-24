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
    # Checks the proof files in these files and folders, or in the whole project. It raises, and says what is wrong with every rule that
    # doesn't pass, wherever it is called. In a class body, that is while the files are loaded, so no test runs then.
    #
    # A test that passes is no proof. holdsup can only run Ruby code on many inputs, which it calls TESTED. `accept` says which
    # verdicts besides PROVEN pass: BOUNDED, TESTED or UNKNOWN.
    #
    # It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says.
    #
    # RSpec's `--only-failures` leaves out what passed before, also when the code has changed since. Nothing here can prevent that.
    def check_contracts(*paths, accept: ["TESTED"])
      Testing.run(paths, accept).each do |id|
        check = proc { assert(true) if respond_to?(:assert) } # Minitest warns about a test that asserts nothing.
        next it(id, &check) if respond_to?(:it)

        name = "test_#{id}"
        name += "'" while method_defined?(name) # Two rules can have the same id.
        define_method(name, &check)
      end
    end

    # The id of each rule.
    def self.run(paths, accept)
      set = ENV["HOLDSUP_BIN"].to_s
      bin = if Gem.win_platform? then windows_engine(set, ENV["PATH"].to_s) else set.empty? ? "holdsup" : set end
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
      left = report["left_out"].to_i
      raise "holdsup left out #{left} proof files, so this would pass without them" if left != 0
      raise "holdsup found no contracts" if report["results"].empty?

      # What holdsup says about files that it didn't check.
      warn err unless err.strip.empty?
      # Here and not in the tests, because nothing runs those if this was called inside a test, or in a class that is none.
      wrong = report["results"].reject { |r| r["ok"] == true }
      raise wrong.map { |r| "#{r["id"]}: #{r["message"]}" }.join("\n") if wrong.any?

      report["results"].map { |r| r["id"] }
    end

    # The full path of the engine on Windows. A script would be run by cmd.exe, which also runs what comes after an `&` in a path.
    def self.windows_engine(set, path)
      raise "HOLDSUP_BIN has to be holdsup.exe itself, not a script" if set.match?(/\.(cmd|bat)[. ]*\z/i)

      name = set.empty? ? "holdsup" : set
      folders = name.match?(%r{[/\\:]}) ? [""] : path.split(";").grep(%r{\A([a-z]:)?[/\\]}i).map { |f| "#{f}/" }
      file = folders.flat_map { |f| [f + name, "#{f}#{name}.exe"] }.find { |f| f.match?(/\.exe\z/i) && File.file?(f) }
      raise "holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is." unless file

      File.expand_path(file)
    end
  end
end
