<?php

use PHPUnit\Framework\TestCase;

/** A run must also fail if the contracts can't be checked and everything else passes. */
final class OtherTest extends TestCase
{
    public function testOther(): void
    {
        self::assertTrue(true);
    }
}
