package Math::RiceMath::FluidParticles::Error;

use strict;
use warnings;

use overload '""' => 'message', fallback => 1;

our $VERSION = '0.1.0';

my @KIND_NAMES = qw(ok invalid_input out_of_range no_value no_convergence null_pointer panic unknown_error);
my %CLASS_OF   = (
    1 => 'InvalidInput',
    2 => 'OutOfRange',
    3 => 'NoValue',
    4 => 'NoConvergence',
    5 => 'NullPointer',
    6 => 'Panic',
);
my @NUMBER_FIELDS = (
    [ 1,  'expected' ],
    [ 2,  'found' ],
    [ 4,  'index' ],
    [ 8,  'expected_value' ],
    [ 16, 'found_value' ],
);

for my $name (qw(status kind kind_name field reason position expected found index expected_value found_value))
{
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- the accessors are made from one list
    no strict 'refs';
    *{$name} = sub { return $_[0]{$name} };
}

sub new {
    my ( $class, %arg ) = @_;
    return bless {%arg}, $class;
}

sub throw {
    my ( $class, @arg ) = @_;
    die $class->new(@arg);
}

sub message {
    my ($self) = @_;
    my $field = defined $self->{field} && length $self->{field} ? " $self->{field}:" : q{};
    return sprintf '%s:%s %s', $self->{kind_name} // 'error', $field, $self->{reason} // q{};
}

# Throws the class of the kind of a non-zero C status, with the fields of the C detail record.
sub throw_status {
    my ( $class, $status, $detail ) = @_;
    my $kind = $status & 255;
    $kind = 7 if $kind > 7 || $kind == 0;
    my %arg = (
        status    => $status,
        kind      => $kind,
        kind_name => $KIND_NAMES[$kind],
        position  => ( $status >> 8 ) - 1,
        field     => _text( $detail->field ),
        reason    => _text( $detail->reason ),
    );
    my $set = $detail->set;
    for my $pair (@NUMBER_FIELDS) {
        my ( $bit, $name ) = @{$pair};
        $arg{$name} = $detail->$name if $set & $bit;
    }
    my $target = __PACKAGE__ . q{::} . ( $CLASS_OF{$kind} // 'UnknownError' );
    $target->throw(%arg);
}

sub _text {
    my ($text) = @_;
    $text //= q{};
    $text =~ s/\0.*//sxm;
    return $text;
}

package Math::RiceMath::FluidParticles::Error::InvalidInput;
use parent -norequire, 'Math::RiceMath::FluidParticles::Error';

package Math::RiceMath::FluidParticles::Error::OutOfRange;
use parent -norequire, 'Math::RiceMath::FluidParticles::Error';

package Math::RiceMath::FluidParticles::Error::NoValue;
use parent -norequire, 'Math::RiceMath::FluidParticles::Error';

package Math::RiceMath::FluidParticles::Error::NoConvergence;
use parent -norequire, 'Math::RiceMath::FluidParticles::Error';

package Math::RiceMath::FluidParticles::Error::NullPointer;
use parent -norequire, 'Math::RiceMath::FluidParticles::Error';

package Math::RiceMath::FluidParticles::Error::Panic;
use parent -norequire, 'Math::RiceMath::FluidParticles::Error';

package Math::RiceMath::FluidParticles::Error::UnknownError;
use parent -norequire, 'Math::RiceMath::FluidParticles::Error';

package Math::RiceMath::FluidParticles::Error::LibraryNotFound;
use parent -norequire, 'Math::RiceMath::FluidParticles::Error';

1;

__END__

=head1 NAME

Math::RiceMath::FluidParticles::Error - error classes of Math::RiceMath::FluidParticles

=head1 DESCRIPTION

A function that gets a non-zero status from the C library throws an object of the class of
the kind of the status. All classes inherit from this class and stringify to the message.

=head1 METHODS

=head2 status, kind, kind_name, field, reason, position

The status of the C call, its kind (1 to 7), the name of the kind, the name of the input,
the text of the reason and the zero-based C argument position (-1 if none).

=head2 expected, found, index, expected_value, found_value

The number fields that the C detail marks in its set mask; the other fields are undef.

=head2 throw

Class method: dies with a new object made from the given key and value pairs.

=head2 message

The text that the object gives as a string.

=head1 CLASSES

C<InvalidInput>, C<OutOfRange>, C<NoValue>, C<NoConvergence>, C<NullPointer>, C<Panic> and
C<UnknownError>, each below C<Math::RiceMath::FluidParticles::Error::>, one for each C kind;
and C<LibraryNotFound>, which the loader throws when the C library is missing.

=cut
