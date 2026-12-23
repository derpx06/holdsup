# PHP

**holdsup can only test PHP, not prove it.** It runs each function on many inputs, and the answer is `TESTED`. Say that in reports.
The names of proof files end with `.proof.php`.

```php
<?php
// price.proof.php
use function Holdsup\{contract, int};

require_once __DIR__ . '/price.php';

contract('applyDiscount',
    inputs: ['price' => int(0, 1_000_000), 'off' => int(0, 100)], // the names of the parameters
    requires: ['it fits' => fn($price, $off) => $off <= $price], // what callers promise
    ensures: [
        'never negative' => fn($result) => $result >= 0,
        'never above the price' => fn($result, $price) => $result <= $price, // the result, and inputs by name
    ],
);
```

```php
<?php
// tests/ContractsTest.php, for PHPUnit
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;

final class ContractsTest extends TestCase
{
    public static function contracts(): iterable { return \Holdsup\checkContracts('src'); }

    #[DataProvider('contracts')]
    public function testContract(bool $ok, string $message): void { self::assertTrue($ok, $message); }
}
```
