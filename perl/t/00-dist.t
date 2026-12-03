use strict;
use warnings;

use Test2::V0;
use File::Find ();
use FindBin ();
use File::Spec ();

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );

my %on_disk;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $root );
            $rel =~ s{\\}{/}gxms;
            $on_disk{$rel} = 1;
        },
    },
    $root
);

open my $fh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or die "MANIFEST: $!";
my %listed = map { s/\s+\z//xms; $_ => 1 } grep { /\S/xms } <$fh>;
close $fh or die "MANIFEST: $!";

is( [ grep { !$listed{$_} } sort keys %on_disk ], [], 'every file is in MANIFEST' );
is( [ grep { !$on_disk{$_} } sort keys %listed ],  [], 'every MANIFEST line exists' );

my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
open my $cfh, '<', $cargo or die "Cargo.toml: $!";
my ($version) = map { /^version\s*=\s*"([^"]+)"/xms ? $1 : () } <$cfh>;
close $cfh or die "Cargo.toml: $!";

require Math::RiceMath::FluidParticles;
is( $Math::RiceMath::FluidParticles::VERSION, $version, 'VERSION equals Cargo.toml' );
ok( lives { Math::RiceMath::FluidParticles->import }, 'module loads' );

done_testing;
