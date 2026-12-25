package Math::RiceMath::FluidParticles::FFI;

use strict;
use warnings;

use Carp                                  qw(carp croak);
use File::Basename                        ();
use Scalar::Util                          ();
use File::Spec                            ();
use Math::RiceMath::FluidParticles::Error ();

our $VERSION = 'v0.1.2';

my ( $ffi, %function );

my $RELEASES = 'https://github.com/ricemath/ricemath-fluid-particles/releases';

sub library_names {
    my ($os) = @_;
    $os //= $^O;
    return ( 'ricemath_fluid_particles_capi.dll', 'libricemath_fluid_particles_capi.dll' )
        if $os eq 'MSWin32';
    return ('libricemath_fluid_particles_capi.dylib') if $os eq 'darwin';
    return ('libricemath_fluid_particles_capi.so');
}

sub _first_in {
    my ( $dirs, $names ) = @_;
    for my $dir ( @{$dirs} ) {
        next if !defined $dir || !length $dir;
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $dir, $name );
            return $path if -f $path;
        }
    }
    return;
}

sub _path_list {
    my ($value) = @_;
    return () if !defined $value || !length $value;
    my $separator = $^O eq 'MSWin32' ? q{;} : q{:};
    return split /\Q$separator\E/xms, $value;
}

sub _alien_library {
    my ($names) = @_;
    my $found = eval {
        require Alien::RiceMath;
        my @dynamic = Alien::RiceMath->dynamic_libs;
        _first_in( \@dynamic, $names ) // $dynamic[0];
    };
    return $found && -f $found ? $found : undef;
}

sub _checklib_library {
    my $found = eval {
        require FFI::CheckLib;
        FFI::CheckLib::find_lib( lib => 'ricemath_fluid_particles_capi' );
    };
    return $found && -f $found ? $found : undef;
}

sub _not_found {
    my ($why) = @_;
    my @name = library_names();
    return Math::RiceMath::FluidParticles::Error::LibraryNotFound->throw(
        kind_name => 'library_not_found',
        reason    => "$why; set RICEMATH_FLUID_PARTICLES_LIB to $name[0] "
            . "or download a prebuilt archive from $RELEASES",
    );
}

sub find_library {
    my @name = library_names();
    my $env  = $ENV{RICEMATH_FLUID_PARTICLES_LIB};
    if ( defined $env && length $env ) {
        return $env if -f $env;
        return _not_found("RICEMATH_FLUID_PARTICLES_LIB names a missing file: $env");
    }
    my $found = _alien_library( \@name );
    return $found if defined $found;
    my @share
        = map { File::Spec->catdir( $_, 'auto', 'share', 'dist', 'Math-RiceMath-FluidParticles' ) }
        grep { !ref } @INC;
    $found = _first_in( \@share, \@name );
    return $found if defined $found;
    $found = _checklib_library();
    return $found if defined $found;
    my @system = (
        _path_list( $ENV{LD_LIBRARY_PATH} ),
        _path_list( $ENV{DYLD_LIBRARY_PATH} ),
        ( $^O eq 'MSWin32' ? _path_list( $ENV{PATH} ) : () ),
        qw(/usr/local/lib /usr/lib /opt/homebrew/lib),
    );
    $found = _first_in( \@system, \@name );
    return $found if defined $found;
    my $here = File::Basename::dirname( File::Spec->rel2abs(__FILE__) );
    my $root = File::Spec->catdir( $here, ( File::Spec->updir ) x 5 );
    $found = _first_in( [ File::Spec->catdir( $root, 'target', 'release' ) ], \@name );
    return $found if defined $found;
    return _not_found('C library not found');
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

# Measured call. $name: the input names. Each argument is a number or { value => ..., std_dev => ... }.
# Records are independent inputs. The result is { value, std_dev, gradient, unavailable }.
sub call_uncertain {
    my ( $cname, $type, $name, @arg ) = @_;
    my ( @value, @std );
    for my $index ( 0 .. $#arg ) {
        my ( $v, $s ) = _measured( $name->[$index], $arg[$index] );
        push @value, $v;
        push @std,   $s;
    }
    my $count = scalar @arg;
    my $short = $type eq 'float' ? '_f32' : q{};
    ( my $base = $cname ) =~ s/_f32\z//xms;
    my $pname = "${base}_propagate$short";
    Math::RiceMath::FluidParticles::Measured::layout();
    my $fn = $function{$pname} //= _ffi()->function(
        $pname => [
            "${type}[$count]",
            "${type}[$count]",
            'opaque',
            $type eq 'float'
            ? 'record(Math::RiceMath::FluidParticles::MeasuredF32)*'
            : 'record(Math::RiceMath::FluidParticles::Measured)*',
            "${type}[$count]",
            'detail_t'
        ] => 'sint32'
    );
    my $detail = Math::RiceMath::FluidParticles::Detail->new;
    my $out    = (
        $type eq 'float'
        ? 'Math::RiceMath::FluidParticles::MeasuredF32'
        : 'Math::RiceMath::FluidParticles::Measured'
    )->new;
    my @gradient = (0) x $count;
    my $status   = $fn->call( \@value, \@std, undef, $out, \@gradient, $detail );
    Math::RiceMath::FluidParticles::Error->throw_status( $status, $detail ) if $status;
    return _result( $out, \@gradient, $name );
}

sub _finite {
    my ($x) = @_;
    return defined $x && !ref $x && $x == $x && $x != 9**9**9 && $x != -9**9**9;
}

sub _measured {
    my ( $input, $arg ) = @_;
    return ( $arg, 0 ) if !ref $arg;
    croak "$input: a RiceMath Uncertain object is refused because its correlations would be lost; "
        . 'pass { value => ..., std_dev => ... } for an independent input'
        if Scalar::Util::blessed($arg);
    croak "$input: an uncertain input is { value => ..., std_dev => ... }" if ref $arg ne 'HASH';
    my ( $v, $s ) = @{$arg}{qw(value std_dev)};
    Math::RiceMath::FluidParticles::Error::InvalidInput->throw(
        kind_name => 'invalid_input',
        field     => $input,
        reason    => "$input: value must be a finite number",
    ) if !_finite($v);
    Math::RiceMath::FluidParticles::Error::InvalidInput->throw(
        kind_name => 'invalid_input',
        field     => 'std_dev',
        reason    => "std_dev of $input must be finite and not negative",
    ) if !_finite($s) || $s < 0;
    return ( $v, $s );
}

sub _result {
    my ( $out, $gradient, $name ) = @_;
    my ( $value, $std, $note )    = ( $out->value, $out->std_dev, $out->note );
    my ( $kind, $position )       = ( $note & 255, ( $note >> 8 ) - 1 );
    my %result = ( unavailable => {} );
    if ( $kind == 1 ) {
        my $input = $position >= 0 && defined $name->[$position] ? $name->[$position] : 'input';
        carp "near_limit: $input is within two standard deviations of its limit";
    }
    if ( $kind == 2 || $value != $value || $std != $std ) {
        $result{unavailable}{value} = 'the output has no uncertainty at this point';
        croak 'unavailable: no output remains (value: the output has no uncertainty at this point)';
    }
    $result{value}    = $value;
    $result{std_dev}  = $std;
    $result{gradient} = [ map { $_ == $_ ? $_ : undef } @{$gradient} ];
    return \%result;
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

# basset_history_force: $samples is an array ref of relative velocities. The C call has the
# pointer and the count.
sub call_basset_history_force {
    my ( $name, $cname, $type, $samples, @arg ) = @_;
    croak "$name needs (relative_velocity, dt, diameter, rho_fluid, mu)" if @arg != 4;
    Math::RiceMath::FluidParticles::Error::InvalidInput->throw(
        kind_name => 'invalid_input',
        reason    => 'relative_velocity must be an array reference',
    ) if ref $samples ne 'ARRAY';
    my $count = scalar @{$samples};
    my $fn    = $function{$cname}
        //= _ffi()
        ->function(
        $cname => [ "${type}[]", 'size_t', ($type) x 4, "${type}*", 'detail_t' ] => 'sint32' );
    my $detail = Math::RiceMath::FluidParticles::Detail->new;
    my $out    = 0;
    my $status = $fn->call( [ @{$samples}, 0 ], $count, @arg, \$out, $detail );
    Math::RiceMath::FluidParticles::Error->throw_status( $status, $detail ) if $status;
    return $out;
}

# particle_trajectory_step: the state and fluid velocity are array refs. An error in the drag
# callback is saved, and it is thrown again after the C call returns.
sub call_particle_trajectory_step {
    my ( $name, $cname, $type, @given ) = @_;
    my $drag = pop @given;
    croak "$name needs (state, diameter, rho_particle, rho_fluid, mu, g, fluid_velocity, dt, drag)"
        if @given != 8 || ref $drag ne 'CODE';
    my ( $state, @scalar ) = @given;
    my ( $fluid, $dt )     = splice @scalar, 5, 2;
    my $fn = $function{$cname} //= _ffi()->function(
        $cname => [
            $type eq 'float' ? 'drag_fn_f32' : 'drag_fn',
            'opaque',     "${type}[4]", ($type) x 5,
            "${type}[2]", $type, "${type}[4]", 'detail_t'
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
    my @out    = ( 0, 0, 0, 0 );
    my $status = $fn->call( $closure, undef, [ @{$state} ], @scalar, [ @{$fluid} ], $dt, \@out,
        $detail );
    die $saved                                                              if $failed;    ## no critic (ErrorHandling::RequireCarping) -- the saved exception, unchanged
    Math::RiceMath::FluidParticles::Error->throw_status( $status, $detail ) if $status;
    return [@out];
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

## no critic (Modules::ProhibitMultiplePackages) -- keep the measured output records with the loader
package Math::RiceMath::FluidParticles::Measured;
my $m_laid;

sub layout {
    return if $m_laid++;
    require FFI::Platypus::Record;
    FFI::Platypus::Record::record_layout_1(
        double => 'value',
        double => 'std_dev',
        sint32 => 'note'
    );

    package Math::RiceMath::FluidParticles::MeasuredF32;
    FFI::Platypus::Record::record_layout_1(
        float  => 'value',
        float  => 'std_dev',
        sint32 => 'note'
    );
    return;
}

1;

__END__

=head1 NAME

Math::RiceMath::FluidParticles::FFI - internal loader of the C library

=head1 DESCRIPTION

Internal. Finds the library, binds each
C function on first use and throws C<Math::RiceMath::FluidParticles::Error::LibraryNotFound>
when no library exists.

The search order is: C<RICEMATH_FLUID_PARTICLES_LIB>, Alien::RiceMath, the share directory,
FFI::CheckLib and the system directories, then C<target/release> under the repository root.
The subs C<call>, C<find_library> and C<library_names> are internal.

=cut
