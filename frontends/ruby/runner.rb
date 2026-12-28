# frozen_string_literal: true

# Runs the real methods for holdsup. One JSON object per line each way; see protocol/PROTOCOL.md.

require "json"
$LOAD_PATH.unshift(File.join(__dir__, "lib"))
require "holdsup"

module Holdsup
  module Runner
    module_function

    # The source of a rule, to show to people.
    def text(name, rule)
      file, line = rule.source_location
      after = File.readlines(file)[(line - 1)..].join.sub(/\A[^\n]*?#{Regexp.escape(name)}["']?/, "")
      after[/\A\W*?(?:->|lambda|proc)\s*(?:\([^)]*\))?\s*(\{(?:[^{}]|\g<1>)*\})/, 1][1..-2].strip.gsub(/\s+/, " ")
    rescue StandardError
      name
    end

    def describe
      rules = ->(rs) { rs.map { |n, r| { name: n.to_s, text: text(n.to_s, r) } } }
      contracts = CONTRACTS.values.map do |c|
        { id: c.id, label: c.label, file: c.file, line: c.line, inputs: c.inputs.map { |n, d| [n, d.vir] },
          requires: rules[c.requires], ensures: rules[c.ensures], may_fail: c.may_fail && text("may_fail", c.may_fail) }
      end
      { protocol: 1, language: "ruby", contracts: }
    end

    def encode(v)
      case v
      when nil, true, false then v
      when String then v.encode("UTF-8", invalid: :replace, undef: :replace).scrub
      when Symbol then v.to_s
      when Integer then v.abs <= 2**53 ? v : v.to_s
      when Float then v.finite? && !(v.zero? && 1 / v < 0) ? v : FLOATS.key(v) || (v.nan? ? "NaN" : "-0")
      when Array then v.map { |x| encode(x) }
      when Hash, Struct, Data then v.to_h.to_h { |k, x| [k.to_s, encode(x)] }
      when Numeric then v.to_s
      else encode(v.inspect)
      end
    end

    def failure(e) = encode("#{e.class}: #{e.message}")

    def call(c, json)
      # Fresh values each time, so that code which changes its inputs can't affect the rules.
      fresh = -> { c.inputs.to_h { |n, d| [n, d.decode[json[n.to_s]]] } }
      holds = lambda do |rule, *result|
        given = fresh[]
        kinds = rule.parameters
        given = given.slice(*kinds.map(&:last)) unless kinds.any? { |k, _| k == :keyrest }
        true.equal?(rule.call(*result, **given))
      rescue Exception # rubocop:disable Lint/RescueException
        false
      end
      # First of all, and not where a failure counts as one of the code: an input that can't be made is an error.
      keywords = c.fn.parameters.filter_map { |k, n| n if k.start_with?("key") }
      named, plain = fresh[].partition { |n, _| keywords.include?(n) }
      return { allowed: false } unless c.requires.values.all?(&holds)

      begin
        result = c.fn.call(*plain.map(&:last), **named.to_h)
      rescue Exception => e # rubocop:disable Lint/RescueException
        return { allowed: true, threw: failure(e), may_fail: !c.may_fail.nil? && holds[c.may_fail] }
      end
      returned = encode(result)
      rules = c.ensures.to_h do |n, r|
        kept = holds[r, result]
        return { error: "a rule changes the result, which the other rules would then see. Copy it inside that rule" } unless encode(result) == returned

        [n.to_s, kept]
      end
      { allowed: true, returned:, rules: }
    end

    # Standard output belongs to the protocol, so whatever else prints goes to standard error.
    def main
      input, output, files = $stdin.dup, $stdout.dup, ARGV.dup
      $stdin.reopen(File::NULL)
      $stdout.reopen($stderr)
      ARGV.clear
      # A hash keeps only the last of two rules with one name. Ruby itself just warns about it, and says nothing with `-W0`.
      twice = []
      Warning.singleton_class.prepend(Module.new do
        define_method(:warn) do |text, *rest, **more|
          twice << text.strip if text.match?(/key .* is duplicated/m) && files.any? { |f| text.start_with?("#{f}:") }
          super(text, *rest, **more)
        end
      end)
      $VERBOSE = false if $VERBOSE.nil?
      begin
        files.each { |f| Kernel.load(f) }
        broken = "two entries have one name, and Ruby would drop the first: #{twice.first}" if twice.any?
      rescue Exception => e # rubocop:disable Lint/RescueException
        broken = "#{failure(e)}\n#{e.backtrace&.find { |l| !l.start_with?(__dir__) }}"
      end
      while (line = input.gets)
        request = JSON.parse(line)
        begin
          reply =
            if broken then { error: broken }
            elsif request["op"] == "describe" then describe
            elsif request["op"] == "call" then call(CONTRACTS.fetch(request["contract"]), request["inputs"])
            else { error: "unknown request #{request["op"]}" }
            end
          text = JSON.generate(reply)
        rescue Exception => e # rubocop:disable Lint/RescueException
          text = JSON.generate({ error: failure(e) })
        end
        output.puts(text)
        output.flush
      end
    end
  end
end

Holdsup::Runner.main
