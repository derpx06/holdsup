<?php

use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;

final class ContractsTest extends TestCase
{
    public static function contracts(): iterable
    {
        $accept = getenv('ACCEPT');
        return \Holdsup\checkContracts(getenv('PROOFS'), ...($accept === false ? [] : ['accept' => array_filter(explode(' ', $accept))]));
    }

    #[DataProvider('contracts')]
    public function testContract(bool $ok, string $message): void
    {
        self::assertTrue($ok, $message);
    }
}
