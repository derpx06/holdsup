import holdsup.checkContracts
import org.junit.jupiter.api.DynamicTest.dynamicTest
import org.junit.jupiter.api.TestFactory

class ContractsTest {
    private val accept = System.getenv("ACCEPT")?.split(" ")?.filter { it != "" } ?: listOf("TESTED")

    @TestFactory
    fun contracts() = checkContracts(System.getenv("PROOFS"), accept = accept).map { dynamicTest(it.id, it::verify) }
}
