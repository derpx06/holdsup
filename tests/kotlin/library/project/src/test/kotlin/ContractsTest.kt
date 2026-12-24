import holdsup.checkContracts
import org.junit.jupiter.api.Test

class ContractsTest {
    private val accept = System.getenv("ACCEPT")?.split(" ")?.filter { it != "" } ?: listOf("TESTED")

    @Test
    fun contracts() = checkContracts(System.getenv("PROOFS"), accept = accept)
}
