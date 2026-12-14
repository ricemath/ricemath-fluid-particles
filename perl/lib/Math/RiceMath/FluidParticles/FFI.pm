package Math::RiceMath::FluidParticles::FFI;

use strict;
use warnings;

use File::Basename                        ();
use File::Spec                            ();
use Math::RiceMath::FluidParticles::Error ();

our $VERSION = 'v0.1.1';

my ( $ffi, %function );

sub find_library {
    my $ext  = $^O eq 'darwin' ? 'dylib' : 'so';
    my $here = File::Basename::dirname( File::Spec->rel2abs(__FILE__) );
    my $root = File::Spec->catdir( $here, ( File::Spec->updir ) x 5 );
    my $lib  = File::Spec->catfile( $root, 'target', 'release',
        "libricemath_fluid_particles_capi.$ext" );
    my $env       = $ENV{RICEMATH_FLUID_PARTICLES_LIB};
    my @candidate = ( ( defined $env && length $env ? $env : () ), $lib );
    for my $path (@candidate) {
        return $path if -f $path;
    }
    return Math::RiceMath::FluidParticles::Error::LibraryNotFound->throw(
        kind_name => 'library_not_found',
        reason    => 'C library not found; set RICEMATH_FLUID_PARTICLES_LIB or build it at '
            . join( ' or ', @candidate ),
    );
}

sub _ffi {
    return $ffi if $ffi;
    my $lib = find_library();
    require FFI::Platypus;
    FFI::Platypus->VERSION('2.00');
    Math::RiceMath::FluidParticles::Detail::layout();
    my $new = FFI::Platypus->new( api => 2, lib => [$lib] );
    $new->type( 'record(Math::RiceMath::FluidParticles::Detail)*' => 'detail_t' );
    $new->type( '(double,opaque)->double'                         => 'drag_fn' );
    $new->type( '(float,opaque)->float'                           => 'drag_fn_f32' );
    return $ffi = $new;
}

sub call {
    my ( $cname, $type, @arg ) = @_;
    return call_with( $cname, $type, [], [], @arg );
}

# $before: the C types, and $value: the values, of the leading arguments that are not $type.
sub call_with {
    my ( $cname, $type, $before, $value, @arg ) = @_;
    my $fn = $function{$cname} //= _ffi()
        ->function( $cname => [ @{$before}, ($type) x @arg, "${type}*", 'detail_t' ] => 'sint32' );
    my $detail = Math::RiceMath::FluidParticles::Detail->new;
    my $out    = 0;
    my $status = $fn->call( @{$value}, @arg, \$out, $detail );
    Math::RiceMath::FluidParticles::Error->throw_status( $status, $detail ) if $status;
    return $out;
}

# Calls a function that takes a drag callback. A die in the Perl code is caught here (it must not
# unwind through the library): the closure gives NaN, and the saved exception is thrown again
# unchanged after the C call.
sub call_drag {
    my ( $cname, $type, $drag, @arg ) = @_;
    my $fn = $function{$cname} //= _ffi()->function(
        $cname => [
            $type eq 'float' ? 'drag_fn_f32' : 'drag_fn',
            'opaque', ($type) x @arg,
            "${type}*", 'detail_t'
        ] => 'sint32'
    );
    my ( $failed, $saved );
    my $closure = _ffi()->closure(
        sub {
            my ($re) = @_;
            my $value = eval { $drag->($re) };
            return $value if !$@ && defined $value;
            ( $failed, $saved ) = ( 1, $@ ) if $@ && !$failed;
            return 'NaN' + 0;
        }
    );
    my $detail = Math::RiceMath::FluidParticles::Detail->new;
    my $out    = 0;
    my $status = $fn->call( $closure, undef, @arg, \$out, $detail );
    die $saved                                                              if $failed;    ## no critic (ErrorHandling::RequireCarping) -- the saved exception, unchanged
    Math::RiceMath::FluidParticles::Error->throw_status( $status, $detail ) if $status;
    return $out;
}

## no critic (Modules::ProhibitMultiplePackages) -- keep the internal ABI record with its loader
package Math::RiceMath::FluidParticles::Detail;

my $laid_out;

# The record is declared on first use, so that this file compiles without FFI::Platypus.
sub layout {
    return if $laid_out++;
    require FFI::Platypus::Record;
    FFI::Platypus::Record::record_layout_1(
        sint32        => 'code',
        uint32        => 'set',
        uint64        => 'expected',
        uint64        => 'found',
        uint64        => 'index',
        double        => 'expected_value',
        double        => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason',
    );
    return;
}

1;

__END__

=head1 NAME

Math::RiceMath::FluidParticles::FFI - internal loader of the C library

=head1 DESCRIPTION

Internal. Finds the library (C<RICEMATH_FLUID_PARTICLES_LIB>, else
C<target/release/libricemath_fluid_particles_capi.so> under the repository root), binds each
C function on first use and throws C<Math::RiceMath::FluidParticles::Error::LibraryNotFound>
when no library exists.

The subs C<call> and C<find_library> are internal.

=cut
