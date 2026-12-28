<?php

declare(strict_types=1);

// Given the C headers, when the names are read, then each one has a wrapper call or a reason.
require __DIR__ . '/lib.php';

$names = header_functions();
check(count($names) > 0, 'no function found in the C headers');
$wrapper = (string) file_get_contents(dirname(__DIR__) . '/src/FluidParticles.php');
$reasons = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    $parts = explode("\t", $line);
    check(count($parts) === 2 && trim($parts[1]) !== '', "bad line in not-in-this-package.tsv: $line");
    $reasons[$parts[0]] = $parts[1];
}
$missing = [];
foreach ($names as $name) {
    if (!str_contains($wrapper, "'$name'") && !isset($reasons[$name])) {
        $missing[] = $name;
    }
}
check($missing === [], 'no PHP call and no reason for: ' . implode(', ', $missing));
foreach (array_keys($reasons) as $name) {
    check(in_array($name, $names, true), "not-in-this-package.tsv names an unknown function: $name");
}
echo 'coverage: ', count($names), ' functions of the headers, ', count($reasons), " with a reason\n";
