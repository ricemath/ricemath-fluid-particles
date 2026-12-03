package Math::RiceMath::FluidParticles::FFI;

# Internal: finds the C library and calls its functions with a detail record of their own.

use strict;
use warnings;

use File::Basename ();
use File::Spec     ();
use FFI::Platypus 2.00;
use Math::RiceMath::FluidParticles::Error ();

our $VERSION = '0.1.0';

my ( $ffi, %function );

sub library_candidates {
    my $ext  = $^O eq 'darwin' ? 'dylib' : 'so';
    my $here = File::Basename::dirname( File::Spec->rel2abs(__FILE__) );
    my $root = File::Spec->catdir( $here, ( File::Spec->updir ) x 5 );
    my $lib  = File::Spec->catfile( $root, 'target', 'release', "libricemath_fluid_particles_capi.$ext" );
    my $env  = $ENV{RICEMATH_FLUID_PARTICLES_LIB};
    return ( ( defined $env && length $env ? $env : () ), $lib );
}

sub find_library {
    my @candidate = library_candidates();
    for my $path (@candidate) {
        return $path if -f $path;
    }
    Math::RiceMath::FluidParticles::Error::LibraryNotFound->throw(
        kind_name => 'library_not_found',
        reason    => 'C library not found; set RICEMATH_FLUID_PARTICLES_LIB or build it at ' . $candidate[-1],
    );
}

sub _ffi {
    return $ffi if $ffi;
    my $new = FFI::Platypus->new( api => 2, lib => [ find_library() ] );
    $new->type( 'record(Math::RiceMath::FluidParticles::Detail)*' => 'detail_t' );
    return $ffi = $new;
}

# Calls the C function $cname with $type ('double' or 'float') arguments; returns the result.
sub call {
    my ( $cname, $type, @arg ) = @_;
    my $fn = $function{$cname} //= _ffi()->function( $cname => [ ($type) x @arg, "${type}*", 'detail_t' ] => 'int32' );
    my $detail = Math::RiceMath::FluidParticles::Detail->new;
    my $out    = 0;
    my $status = $fn->call( @arg, \$out, $detail );
    Math::RiceMath::FluidParticles::Error->throw_status( $status, $detail ) if $status;
    return $out;
}

package Math::RiceMath::FluidParticles::Detail;

use FFI::Platypus::Record;

record_layout_1(
    int32       => 'code',
    uint32      => 'set',
    uint64      => 'expected',
    uint64      => 'found',
    uint64      => 'index',
    double      => 'expected_value',
    double      => 'found_value',
    'string(32)'  => 'field',
    'string(128)' => 'reason',
);

1;

__END__

=head1 NAME

Math::RiceMath::FluidParticles::FFI - internal loader of the C library

=head1 DESCRIPTION

Internal. Finds the library (C<RICEMATH_FLUID_PARTICLES_LIB>, else
C<target/release/libricemath_fluid_particles_capi.so> under the repository root), binds each
C function on first use and throws C<Math::RiceMath::FluidParticles::Error::LibraryNotFound>
when no library exists.

=head2 call

Calls a C function with its own detail record and throws the error class of a non-zero status.

=head2 find_library

Returns the path of the library or throws C<LibraryNotFound>.

=head2 library_candidates

Returns the two places that C<find_library> looks at.

=cut
