<?php

declare(strict_types=1);

// Given the page, when it is read, then it lists each function and its example gives its output.
require __DIR__ . '/lib.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says in preparation');
check(str_contains($page, "## Release notes"), 'no Release notes section');
check(!str_contains($page, 'composer require ricemath/'), 'the page has a composer require line');
foreach (['Maven Central', 'Packagist', 'NuGet'] as $word) {
    check(!preg_match('/(is|on|in) (the )?' . $word . '/i', $page), "the page claims a package index: $word");
}
$missing = [];
$names = header_functions();
$wrapper = (string) file_get_contents(dirname(__DIR__) . '/src/FluidParticles.php');
foreach (array_unique(array_map('base_name', $names)) as $base) {
    // The number forms of this language come with their own task.
    if (preg_match('/^(.*)_(ratio|i64)$/', $base, $form) === 1
        && in_array($form[1], $names, true)
        && str_contains($wrapper, "'{$form[1]}'")) {
        continue;
    }
    if (!str_contains($page, '`' . camel($base) . '`')) {
        $missing[] = $base;
    }
}
check($missing === [], 'the page table lacks: ' . implode(', ', $missing));
check(preg_match('/```php\n(.*?)```\s*\n+.*?```text\n(.*?)```/s', $page, $found) === 1, 'no example with output');
$file = sys_get_temp_dir() . '/ricemath_php_example_' . getmypid() . '.php';
$code = str_replace('__DIR__ . \'/src/autoload.php\'', var_export(dirname(__DIR__) . '/src/autoload.php', true), $found[1]);
file_put_contents($file, $code);
[$status, $out, $err] = run_php($file);
unlink($file);
check($status === 0 && $err === '', "the example failed: $err");
check($out === $found[2], "the example output differs.\nGot:\n$out\nPage:\n{$found[2]}");
echo "page: the example runs and its output agrees\n";
