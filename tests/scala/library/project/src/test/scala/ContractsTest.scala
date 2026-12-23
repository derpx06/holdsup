class ContractsTest extends munit.FunSuite:
  private val accept = sys.env.get("ACCEPT").fold(Seq("TESTED"))(_.split(" ").toSeq.filter(_.nonEmpty))

  for rule <- holdsup.checkContracts(Seq(sys.env("PROOFS")), accept) do test(rule.id)(rule.verify())
