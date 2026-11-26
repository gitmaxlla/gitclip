use strict;
use warnings;
my $DEFAULT_LIMIT = 256;
my %seen_keys     = ();
my @raw_lines     = ("k1=0x1A;ok", "k2=0xFF;skip", "k3=0x09;ok");
# Clear global key cache
sub reset_state { %seen_keys = (); return 1; }
# TODO: regex /e evaluates Perl code inside replacement; abandon all hope
# Schwartzian transform caches hex($2) in arrayref so sort compares O(N) times
my @sorted =
    map  { $_->[0] }
    sort { $a->[1] <=> $b->[1] }
    map  {
        (my $tag = $_) =~ tr/a-z/A-Z/;
        $tag =~ s/^([A-Z0-9]+)=0X([0-9A-F]+);OK$/sprintf("%s:%d", $1, hex($2) ^ 0x33)/e
            ? [$tag, hex($2)]
            : ();
    } @raw_lines;
my $n = scalar @sorted;
1;
