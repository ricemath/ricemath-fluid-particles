#!/usr/bin/perl
use strict;
use warnings;

use FindBin ();
use lib "$FindBin::Bin/lib";
use Test2::V0;
use Replay qw(read_results replay_row function_names);

# The expected values are the results of the Rust core that the gate writes with the example
# fixture_results; no value is typed here.
my $path = $ENV{RICEMATH_FLUID_PARTICLES_RESULTS};
die "RICEMATH_FLUID_PARTICLES_RESULTS is not set: it must name the file of Rust fixture results\n"
    if !defined $path || !length $path;
die "RICEMATH_FLUID_PARTICLES_RESULTS names a file that is not readable: $path\n" if !-r $path;

my ( $rows, $end ) = read_results($path);

# Given the fixture results, when each R line is replayed, then status, bits and field agree.
my ( @difference, %seen, %count );
for my $row ( @{$rows} ) {
    my ( undef, $type, $name, $id, undef, @want ) = @{$row};
    $count{$type}++;
    $seen{$name}{$type}++;
    my $got = eval { replay_row($row) };
    if ( !$got ) {
        push @difference, "$type $name $id: $@";
        next;
    }
    my @field = qw(status result field);
    for my $index ( 0 .. 2 ) {
        next if $got->[$index] eq $want[$index];
        push @difference, "$type $name $id: $field[$index] $got->[$index] != $want[$index]";
    }
}
note $_ for @difference[ 0 .. ( $#difference < 9 ? $#difference : 9 ) ];
note 'replayed '
    . scalar( @{$rows} )
    . " lines, f64 "
    . ( $count{f64} // 0 )
    . ', f32 '
    . ( $count{f32} // 0 )
    . ', differences '
    . scalar @difference;
is( scalar @difference, 0, 'every R line has the same status, bits and detail field' );

# Given the file, when counted, then the R count equals END and every function has a line.
is( scalar @{$rows}, $end, 'the R count equals END' );
ok( $end > 0, 'the file is not empty' );
my @function = function_names();
is( [ grep { !$seen{$_} } @function ], [], 'every function has a line' );
is( [ grep { !$seen{$_}{f64} || !$seen{$_}{f32} } @function ],
    [], 'every function has both precisions' );
is( [   sort grep {
            my $n = $_;
            !grep { $_ eq $n } @function
        } keys %seen
    ],
    [],
    'every name in the file is in the table'
);

done_testing;
