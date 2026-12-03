package Math::RiceMath::FluidParticles;

use strict;
use warnings;

use Carp qw(croak);
use Exporter 'import';
use Math::RiceMath::FluidParticles::Error ();
use Math::RiceMath::FluidParticles::FFI   ();

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

# One line for each public function: name, then the argument names. The C name is
# rm_fluidparticles_<name>, and <name>_f32 is the single precision twin.
my @TABLE = (
    [ 'stokes_drag_coefficient',                       're' ],
    [ 'oseen_drag_coefficient',                        're' ],
    [ 'schiller_naumann_drag_coefficient',             're' ],
    [ 'clift_gauvin_drag_coefficient',                 're' ],
    [ 'haider_levenspiel_drag_coefficient',            're' ],
    [ 'morrison_drag_coefficient',                     're' ],
    [ 'cheng_drag_coefficient',                        're' ],
    [ 'khan_richardson_drag_coefficient',              're' ],
    [ 'swamee_ojha_drag_coefficient',                  're' ],
    [ 'rouse_drag_coefficient',                        're' ],
    [ 'ergun_minimum_fluidization_reynolds',           'ar', 'voidage', 'sphericity' ],
    [ 'wen_yu_minimum_fluidization_reynolds',          'ar' ],
    [ 'chitester_minimum_fluidization_reynolds',       'ar' ],
    [ 'grace_minimum_fluidization_reynolds',           'ar' ],
);

for my $row (@TABLE) {
    my ( $name, @arg ) = @{$row};
    for my $suffix ( q{}, '_f32' ) {
        my $type  = $suffix ? 'float' : 'double';
        my $cname = "rm_fluidparticles_$name$suffix";
        my $count = scalar @arg;
        my $sub   = sub {
            croak "$name$suffix needs $count arguments (@arg)" if @_ != $count;
            return Math::RiceMath::FluidParticles::FFI::call( $cname, $type, @_ );
        };
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- the public subs are made from the table
        no strict 'refs';
        *{ $name . $suffix } = $sub;
        push @EXPORT_OK, $name . $suffix;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::FluidParticles - Perl binding of the ricemath fluid particles C library

=head1 SYNOPSIS

    use Math::RiceMath::FluidParticles qw(stokes_drag_coefficient);
    my $cd = stokes_drag_coefficient(0.1);

=head1 DESCRIPTION

This module binds the C library of the ricemath fluid particles crate with
L<FFI::Platypus>. Each function takes plain numbers in SI units and returns the result; the
C<_f32> twin computes in single precision. The library is found through the environment
variable C<RICEMATH_FLUID_PARTICLES_LIB> (a path), else under C<target/release/> of the
repository. Functions that the C library does not export yet are not bound.

=head1 FUNCTIONS

=head2 stokes_drag_coefficient, stokes_drag_coefficient_f32

C<(re)>: the Stokes drag coefficient.

=head2 oseen_drag_coefficient, oseen_drag_coefficient_f32

C<(re)>: the Oseen drag coefficient.

=head2 schiller_naumann_drag_coefficient, schiller_naumann_drag_coefficient_f32

C<(re)>: the Schiller-Naumann drag coefficient.

=head2 clift_gauvin_drag_coefficient, clift_gauvin_drag_coefficient_f32

C<(re)>: the Clift-Gauvin drag coefficient.

=head2 haider_levenspiel_drag_coefficient, haider_levenspiel_drag_coefficient_f32

C<(re)>: the Haider-Levenspiel drag coefficient of a sphere.

=head2 morrison_drag_coefficient, morrison_drag_coefficient_f32

C<(re)>: the Morrison drag coefficient.

=head2 cheng_drag_coefficient, cheng_drag_coefficient_f32

C<(re)>: the Cheng drag coefficient.

=head2 khan_richardson_drag_coefficient, khan_richardson_drag_coefficient_f32

C<(re)>: the Khan-Richardson drag coefficient.

=head2 swamee_ojha_drag_coefficient, swamee_ojha_drag_coefficient_f32

C<(re)>: the Swamee-Ojha drag coefficient.

=head2 rouse_drag_coefficient, rouse_drag_coefficient_f32

C<(re)>: the Rouse drag coefficient.

=head2 ergun_minimum_fluidization_reynolds, ergun_minimum_fluidization_reynolds_f32

C<(ar, voidage, sphericity)>: the Reynolds number at minimum fluidization from the Ergun equation.

=head2 wen_yu_minimum_fluidization_reynolds, wen_yu_minimum_fluidization_reynolds_f32

C<(ar)>: the Wen-Yu correlation of the Reynolds number at minimum fluidization.

=head2 chitester_minimum_fluidization_reynolds, chitester_minimum_fluidization_reynolds_f32

C<(ar)>: the Chitester correlation of the Reynolds number at minimum fluidization.

=head2 grace_minimum_fluidization_reynolds, grace_minimum_fluidization_reynolds_f32

C<(ar)>: the Grace correlation of the Reynolds number at minimum fluidization.

=head1 ERRORS

A non-zero C status throws an object of a class below
L<Math::RiceMath::FluidParticles::Error>: C<InvalidInput>, C<OutOfRange>, C<NoValue>,
C<NoConvergence>, C<NullPointer>, C<Panic> or C<UnknownError>. A missing library throws
C<LibraryNotFound>. The object has the fields C<status>, C<kind>, C<kind_name>, C<field>,
C<reason> and C<position>, and the number fields that the C detail marks.

=head1 LICENSE

MIT OR Apache-2.0

=cut
