package Math::RiceMath::FluidParticles;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::FluidParticles - Perl binding of the ricemath fluid particles C library

=head1 SYNOPSIS

    use Math::RiceMath::FluidParticles ();
    print $Math::RiceMath::FluidParticles::VERSION, "\n";

=head1 DESCRIPTION

This module binds the C library of the ricemath fluid particles crate with
L<FFI::Platypus>. Later versions add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
