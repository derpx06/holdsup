# frozen_string_literal: true

# The library that `*_proof.rb` files load. It gives the top level of a file `contract`, and the ranges for its inputs.
module Holdsup
  # `vir` is the range as in docs/VIR.md. `decode` makes a Ruby value from its JSON.
  Domain = Struct.new(:vir, :decode)
  Contract = Struct.new(:id, :label, :file, :line, :fn, :inputs, :requires, :ensures, :may_fail)
  # The contracts that were declared, by id.
  CONTRACTS = {}
  FLOATS = { "NaN" => Float::NAN, "Infinity" => Float::INFINITY, "-Infinity" => -Float::INFINITY, "-0" => -0.0 }.freeze

  # What a rule or function that a contract names must look like. A mistake here is not a bug in the code under test.
  def self.check_rule(name, rule, inputs, positional)
    kinds = rule.parameters.map(&:first)
    unknown = rule.parameters.filter_map { |k, n| n if k == :keyreq } - inputs.keys
    raise ArgumentError, "the rule `#{name}` uses `#{unknown.first}`, which is not an input" unless unknown.empty?
    return if kinds.include?(:rest) || kinds.count { |k| %i[req opt].include?(k) } == positional

    raise ArgumentError, "the rule `#{name}` must take #{positional == 1 ? "the result, and then " : ""}inputs as keywords, like `price:`"
  end

  def self.check_inputs(label, fn, inputs)
    return unless fn.parameters.all?(&:last) # Methods written in C don't name their parameters.

    keywords, plain = fn.parameters.partition { |k, _| k.start_with?("key") }
    needed = fn.parameters.filter_map { |k, n| n if %i[req keyreq].include?(k) }
    given = inputs.keys - keywords.map(&:last)
    return if (needed - inputs.keys).empty? && given == plain.map(&:last).first(given.size)

    raise ArgumentError, "the inputs of `#{label}` must have the names and the order of its parameters: #{fn.parameters.map(&:last).join(", ")}"
  end

  private

  # Every Integer, or those from `min` to `max`. `nil` leaves an end open.
  def int(min = nil, max = nil) = Domain.new({ int_range: [min&.to_s, max&.to_s] }, ->(j) { Integer(j) })

  # Every Float, including NaN and infinities. With bounds: every finite Float between them.
  def number(min = nil, max = nil)
    raise ArgumentError, "`number` takes two bounds or none" if min.nil? != max.nil?

    bits = ->(x) { format("0x%016x", [Float(x)].pack("G").unpack1("Q>")) }
    Domain.new(min ? { f64_range: [bits[min], bits[max]] } : { f64_any: true }, ->(j) { FLOATS.fetch(j) { j.to_f } })
  end

  def bool = Domain.new({ bool_any: true }, ->(j) { j })

  # One of these strings or symbols.
  def one_of(*values)
    Domain.new({ union_of: values.map { |v| [v.to_s, { unit_any: true }] } }, ->(j) { values.find { |v| v.to_s == j }.dup })
  end

  def array(item, max:, min: 0) = Domain.new({ array_of: item.vir, min:, max: }, ->(j) { j.map(&item.decode) })

  # An Array with exactly these items.
  def tuple(*items)
    Domain.new({ record_of: items.each_with_index.map { |d, i| [i.to_s, d.vir] } }, ->(j) { items.zip(j).map { |d, x| d.decode[x] } })
  end

  # A Hash with symbols as keys.
  def record(**fields)
    Domain.new({ record_of: fields.map { |n, d| [n.to_s, d.vir] } }, ->(j) { fields.to_h { |n, d| [n, d.decode[j[n.to_s]]] } })
  end

  # A value or nil.
  def optional(item) = Domain.new({ option_of: item.vir }, ->(j) { j.nil? ? nil : item.decode[j] })

  # States what `fn` (a Method or a lambda) must do for every input in the ranges. Rules are lambdas. `ensures` rules take the
  # result, and all rules take the inputs that they need as keywords. `may_fail` says for which inputs `fn` may raise.
  def contract(fn, inputs:, ensures: {}, requires: {}, may_fail: nil, name: nil)
    owner = fn.receiver if fn.is_a?(Method) && fn.receiver.is_a?(Module)
    label = name || (fn.is_a?(Proc) ? "function" : [owner, fn.name].compact.join("."))
    Holdsup.check_inputs(label, fn, inputs)
    requires.each { |n, r| Holdsup.check_rule(n, r, inputs, 0) }
    ensures.each { |n, r| Holdsup.check_rule(n, r, inputs, 1) }
    Holdsup.check_rule("may_fail", may_fail, inputs, 0) if may_fail
    at = caller_locations(1, 1).first
    file = File.realpath(at.absolute_path).delete_prefix("#{File.realpath(Dir.pwd)}/")
    base = "#{file}##{label}"
    n = 1 + CONTRACTS.keys.count { |id| id.sub(/\.\d+\z/, "") == base }
    id = n == 1 ? base : "#{base}.#{n}"
    CONTRACTS[id] = Contract.new(id, label, file, at.lineno, fn, inputs, requires, ensures, may_fail)
  end
end

TOPLEVEL_BINDING.receiver.extend(Holdsup)
