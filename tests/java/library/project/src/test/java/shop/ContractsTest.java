package shop;

import static org.junit.jupiter.api.DynamicTest.dynamicTest;

import holdsup.Contracts;
import java.util.List;
import java.util.stream.Stream;
import org.junit.jupiter.api.DynamicTest;
import org.junit.jupiter.api.TestFactory;

class ContractsTest {
  @TestFactory
  Stream<DynamicTest> contracts() {
    String accept = System.getenv("ACCEPT");
    String proofs = System.getenv("PROOFS");
    List<String> rules = proofs == null ? Contracts.check() : Contracts.check(List.of(proofs.split("\\|")), accept == null ? new String[0] : accept.split(" "));
    return rules.stream().map(rule -> dynamicTest(rule, () -> {}));
  }
}
