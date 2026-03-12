use std::{
    fmt::{self, Debug, Display},
    io,
    iter::Sum,
    ops::{Add, AddAssign},
};

use itertools::Itertools;
use rand::seq::SliceRandom;

#[derive(Clone, Copy, PartialEq)]
enum Suit {
    Spade,
    Diamond,
    Heart,
    Club,
}

const SUITS: [Suit; 4] = [Suit::Spade, Suit::Diamond, Suit::Heart, Suit::Club];

#[derive(Clone, Copy, PartialEq)]
enum Value {
    Ace,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
}

#[derive(Clone)]
struct PokerCard {
    suit: Suit,
    value: Value,
}

impl Display for Suit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Spade => write!(f, "♠"),
            Self::Diamond => write!(f, "♦"),
            Self::Heart => write!(f, "♥"),
            Self::Club => write!(f, "♣"),
        }
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ace => write!(f, "A"),
            Self::Two => write!(f, "2"),
            Self::Three => write!(f, "3"),
            Self::Four => write!(f, "4"),
            Self::Five => write!(f, "5"),
            Self::Six => write!(f, "6"),
            Self::Seven => write!(f, "7"),
            Self::Eight => write!(f, "8"),
            Self::Nine => write!(f, "9"),
            Self::Ten => write!(f, "10"),
            Self::Jack => write!(f, "J"),
            Self::Queen => write!(f, "Q"),
            Self::King => write!(f, "K"),
        }
    }
}

impl Display for PokerCard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.suit {
            Suit::Spade => write!(f, "\x1b[1;37m{} {}\x1b[0m", self.suit, self.value),
            Suit::Diamond => write!(f, "\x1b[1;34m{} {}\x1b[0m", self.suit, self.value),
            Suit::Club => write!(f, "\x1b[1;32m{} {}\x1b[0m", self.suit, self.value),
            Suit::Heart => write!(f, "\x1b[1;31m{} {}\x1b[0m", self.suit, self.value),
        }
        //write!(f, "{} {}", self.suit, self.value)
    }
}

impl Debug for PokerCard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self)
    }
}

const FULL_DECK: [PokerCard; 52] = [
    PokerCard {
        suit: Suit::Spade,
        value: Value::Ace,
    },
    PokerCard {
        suit: Suit::Spade,
        value: Value::Two,
    },
    PokerCard {
        suit: Suit::Spade,
        value: Value::Three,
    },
    PokerCard {
        suit: Suit::Spade,
        value: Value::Four,
    },
    PokerCard {
        suit: Suit::Spade,
        value: Value::Five,
    },
    PokerCard {
        suit: Suit::Spade,
        value: Value::Six,
    },
    PokerCard {
        suit: Suit::Spade,
        value: Value::Seven,
    },
    PokerCard {
        suit: Suit::Spade,
        value: Value::Eight,
    },
    PokerCard {
        suit: Suit::Spade,
        value: Value::Nine,
    },
    PokerCard {
        suit: Suit::Spade,
        value: Value::Ten,
    },
    PokerCard {
        suit: Suit::Spade,
        value: Value::Jack,
    },
    PokerCard {
        suit: Suit::Spade,
        value: Value::Queen,
    },
    PokerCard {
        suit: Suit::Spade,
        value: Value::King,
    },
    PokerCard {
        suit: Suit::Diamond,
        value: Value::Ace,
    },
    PokerCard {
        suit: Suit::Diamond,
        value: Value::Two,
    },
    PokerCard {
        suit: Suit::Diamond,
        value: Value::Three,
    },
    PokerCard {
        suit: Suit::Diamond,
        value: Value::Four,
    },
    PokerCard {
        suit: Suit::Diamond,
        value: Value::Five,
    },
    PokerCard {
        suit: Suit::Diamond,
        value: Value::Six,
    },
    PokerCard {
        suit: Suit::Diamond,
        value: Value::Seven,
    },
    PokerCard {
        suit: Suit::Diamond,
        value: Value::Eight,
    },
    PokerCard {
        suit: Suit::Diamond,
        value: Value::Nine,
    },
    PokerCard {
        suit: Suit::Diamond,
        value: Value::Ten,
    },
    PokerCard {
        suit: Suit::Diamond,
        value: Value::Jack,
    },
    PokerCard {
        suit: Suit::Diamond,
        value: Value::Queen,
    },
    PokerCard {
        suit: Suit::Diamond,
        value: Value::King,
    },
    PokerCard {
        suit: Suit::Heart,
        value: Value::Ace,
    },
    PokerCard {
        suit: Suit::Heart,
        value: Value::Two,
    },
    PokerCard {
        suit: Suit::Heart,
        value: Value::Three,
    },
    PokerCard {
        suit: Suit::Heart,
        value: Value::Four,
    },
    PokerCard {
        suit: Suit::Heart,
        value: Value::Five,
    },
    PokerCard {
        suit: Suit::Heart,
        value: Value::Six,
    },
    PokerCard {
        suit: Suit::Heart,
        value: Value::Seven,
    },
    PokerCard {
        suit: Suit::Heart,
        value: Value::Eight,
    },
    PokerCard {
        suit: Suit::Heart,
        value: Value::Nine,
    },
    PokerCard {
        suit: Suit::Heart,
        value: Value::Ten,
    },
    PokerCard {
        suit: Suit::Heart,
        value: Value::Jack,
    },
    PokerCard {
        suit: Suit::Heart,
        value: Value::Queen,
    },
    PokerCard {
        suit: Suit::Heart,
        value: Value::King,
    },
    PokerCard {
        suit: Suit::Club,
        value: Value::Ace,
    },
    PokerCard {
        suit: Suit::Club,
        value: Value::Two,
    },
    PokerCard {
        suit: Suit::Club,
        value: Value::Three,
    },
    PokerCard {
        suit: Suit::Club,
        value: Value::Four,
    },
    PokerCard {
        suit: Suit::Club,
        value: Value::Five,
    },
    PokerCard {
        suit: Suit::Club,
        value: Value::Six,
    },
    PokerCard {
        suit: Suit::Club,
        value: Value::Seven,
    },
    PokerCard {
        suit: Suit::Club,
        value: Value::Eight,
    },
    PokerCard {
        suit: Suit::Club,
        value: Value::Nine,
    },
    PokerCard {
        suit: Suit::Club,
        value: Value::Ten,
    },
    PokerCard {
        suit: Suit::Club,
        value: Value::Jack,
    },
    PokerCard {
        suit: Suit::Club,
        value: Value::Queen,
    },
    PokerCard {
        suit: Suit::Club,
        value: Value::King,
    },
];

#[derive(PartialEq)]
enum PokerHand {
    RoyalFlush,
    StraightFlush(Value), // Highest card value
    Quads(Value, Value),
    FullHouse(Value, Value), // Aces Full of Sixes is (Ace, Six)
    Flush(Value, Value, Value, Value, Value), // All five cards
    Straight(Value),         // Highest card value
    Trips(Value, Value, Value), // (trips, fourth_card, fifth_card)
    TwoPair(Value, Value, Value), // (large_pair, small_pair, fifth_card)
    OnePair(Value, Value, Value, Value), // (pair, third_card, fourth_card, fifth_card)
    HighCard(Value, Value, Value, Value, Value),
}

impl Display for PokerHand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RoyalFlush => write!(f, "Royal Flush"),
            Self::StraightFlush(value) => write!(f, "Straight Flush ({})", value),
            Self::Quads(value, value1) => write!(f, "Quads ({}), {}", value, value1),
            Self::FullHouse(value, value1) => write!(f, "Full House ({} on {})", value, value1),
            Self::Flush(value, value1, value2, value3, value4) => write!(
                f,
                "Flush ({} {} {} {} {})",
                value, value1, value2, value3, value4
            ),
            Self::Straight(value) => write!(f, "Straight ({})", value),
            Self::Trips(value, value1, value2) => {
                write!(f, "Trips ({}), {} {}", value, value1, value2)
            }
            Self::TwoPair(value, value1, value2) => {
                write!(f, "Two Pair ({} {}), {}", value, value1, value2)
            }
            Self::OnePair(value, value1, value2, value3) => {
                write!(f, "One Pair ({}), {} {} {}", value, value1, value2, value3)
            }
            Self::HighCard(value, value1, value2, value3, value4) => write!(
                f,
                "High Card {} {} {} {} {}",
                value, value1, value2, value3, value4
            ),
        }
    }
}

impl From<Value> for u8 {
    fn from(val: Value) -> Self {
        match val {
            Value::Two => 2,
            Value::Three => 3,
            Value::Four => 4,
            Value::Five => 5,
            Value::Six => 6,
            Value::Seven => 7,
            Value::Eight => 8,
            Value::Nine => 9,
            Value::Ten => 10,
            Value::Jack => 11,
            Value::Queen => 12,
            Value::King => 13,
            Value::Ace => 14,
        }
    }
}

impl From<u8> for Value {
    fn from(value: u8) -> Self {
        match value {
            2 => Self::Two,
            3 => Self::Three,
            4 => Self::Four,
            5 => Self::Five,
            6 => Self::Six,
            7 => Self::Seven,
            8 => Self::Eight,
            9 => Self::Nine,
            10 => Self::Ten,
            11 => Self::Jack,
            12 => Self::Queen,
            13 => Self::King,
            14 => Self::Ace,
            _ => unreachable!(),
        }
    }
}

fn get_poker_hand_value(hand: &PokerHand) -> u32 {
    match *hand {
        PokerHand::HighCard(a, b, c, d, e) => {
            let (a, b, c, d, e): (u8, u8, u8, u8, u8) =
                (a.into(), b.into(), c.into(), d.into(), e.into());
            ((((((((a as u32) << 4) + (b as u32)) << 4) + (c as u32)) << 4) + (d as u32)) << 4)
                + (e as u32)
        }
        PokerHand::OnePair(pair, a, b, c) => {
            let (pair, a, b, c): (u8, u8, u8, u8) = (pair.into(), a.into(), b.into(), c.into());
            16u32.pow(5)
                + ((((((pair as u32) << 4) + (a as u32)) << 4) + (b as u32)) << 4)
                + (c as u32)
        }
        PokerHand::TwoPair(large_pair, small_pair, a) => {
            let (large_pair, small_pair, a): (u8, u8, u8) =
                (large_pair.into(), small_pair.into(), a.into());
            16u32.pow(5)
                + 16u32.pow(4)
                + ((((large_pair as u32) << 4) + (small_pair as u32)) << 4)
                + (a as u32)
        }
        PokerHand::Trips(trip, a, b) => {
            let (trip, a, b): (u8, u8, u8) = (trip.into(), a.into(), b.into());

            16u32.pow(5)
                + 16u32.pow(4)
                + 16u32.pow(3)
                + ((((trip as u32) << 4) + (a as u32)) << 4)
                + (b as u32)
        }
        PokerHand::Straight(high) => {
            let high: u8 = high.into();

            16u32.pow(5) + 16u32.pow(4) + 16u32.pow(3) * 2 + (high as u32)
        }
        PokerHand::Flush(a, b, c, d, e) => {
            let (a, b, c, d, e): (u8, u8, u8, u8, u8) =
                (a.into(), b.into(), c.into(), d.into(), e.into());
            16u32.pow(5)
                + 16u32.pow(4)
                + 16u32.pow(3) * 2
                + 16u32
                + ((((((((a as u32) << 4) + (b as u32)) << 4) + (c as u32)) << 4) + (d as u32))
                    << 4)
                + (e as u32)
        }
        PokerHand::FullHouse(trip, pair) => {
            let (trip, pair): (u8, u8) = (trip.into(), pair.into());
            16u32.pow(5) * 2
                + 16u32.pow(4)
                + 16u32.pow(3) * 2
                + 16u32
                + ((trip as u32) << 4)
                + (pair as u32)
        }
        PokerHand::Quads(quad, a) => {
            let (quad, a): (u8, u8) = (quad.into(), a.into());
            16u32.pow(5) * 2
                + 16u32.pow(4)
                + 16u32.pow(3) * 2
                + 16u32.pow(2)
                + 16u32
                + ((quad as u32) << 4)
                + (a as u32)
        }
        PokerHand::StraightFlush(high) => {
            let high: u8 = high.into();
            16u32.pow(5) * 2
                + 16u32.pow(4)
                + 16u32.pow(3) * 2
                + 16u32.pow(2) * 2
                + 16u32
                + (high as u32)
        }
        PokerHand::RoyalFlush => 16u32.pow(6),
    }
}

#[derive(Clone, Copy, PartialEq)]
struct BlackjackCardValue {
    value: u8,
    aces: u8,
}

impl Add for BlackjackCardValue {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        BlackjackCardValue {
            value: self.value + rhs.value,
            aces: self.aces + rhs.aces,
        }
    }
}

impl AddAssign for BlackjackCardValue {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sum for BlackjackCardValue {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(BlackjackCardValue { value: 0, aces: 0 }, Add::add)
    }
}

impl Display for BlackjackCardValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.aces {
            0 => write!(f, "{}", self.value),
            _ => {
                let mut curr_val = self.value;
                let mut values = vec![0; self.aces as usize + 1];
                for i in 0..=self.aces {
                    values[i as usize] = curr_val;
                    curr_val += 10;
                }
                write!(f, "{:?}", values)
            }
        }
    }
}

fn get_blackjack_card_value(card: &PokerCard) -> BlackjackCardValue {
    match card.value {
        Value::Ace => BlackjackCardValue { value: 1, aces: 1 },
        _ => BlackjackCardValue {
            value: 10u8.min(card.value.into()),
            aces: 0,
        },
    }
}

/*
auto_run implements basic strategy. System does not support surrender or splitting
*/
fn run_blackjack(num_decks: u8, auto_run: bool) {
    let mut rng = rand::rng();

    let mut deck = Vec::<PokerCard>::with_capacity(52 * num_decks as usize);
    for _ in 0..num_decks {
        deck.extend(FULL_DECK);
    }
    deck.shuffle(&mut rng);

    let mut player_net = 0f64;
    let mut count_games = 0;

    loop {
        if deck.len() <= 20 {
            println!("Reshuffling the deck...");
            deck.clear();
            for _ in 0..num_decks {
                deck.extend(FULL_DECK);
            }
            deck.shuffle(&mut rng);
        }

        let mut round_net_change = 0f64;
        let mut player_doubled = false;

        let mut player_cards = vec![deck.pop().unwrap(), deck.pop().unwrap()];
        let mut dealer_cards = vec![deck.pop().unwrap(), deck.pop().unwrap()];

        let mut player_total = player_cards
            .iter()
            .map(get_blackjack_card_value)
            .sum::<BlackjackCardValue>();
        let dealer_total = dealer_cards
            .iter()
            .map(get_blackjack_card_value)
            .sum::<BlackjackCardValue>();

        let player_blackjack = player_total == BlackjackCardValue { value: 11, aces: 1 };
        let dealer_blackjack = dealer_total == BlackjackCardValue { value: 11, aces: 1 };

        println!("Your cards are: {:?}", player_cards);
        println!("Dealer's top card is: {}", dealer_cards[0]);

        match (player_blackjack, dealer_blackjack) {
            (true, false) => {
                println!("Congratulations! You hit blackjack!");
                round_net_change = 1.5;
            }
            (true, true) => {
                println!("Draw: Two blackjacks.");
            }
            (false, true) => {
                println!("Dealer hits blackjack. You lose your bet.");
                round_net_change = -1.0;
            }
            (false, false) => {
                let dealer_upcard_value = get_blackjack_card_value(&dealer_cards[0]);
                println!("{} against a {}", player_total, dealer_upcard_value);

                let mut player_busted = false;

                loop {
                    println!("Action: \n(H)it, (S)tand, (D)ouble");

                    let mut input = String::new();
                    if auto_run {
                        if player_total.aces >= 1 && player_total.value <= 11 {
                            // Softs
                            input = match (player_total.value - 1, dealer_upcard_value.value) {
                                (1..=3, 1..=4) => "H".to_owned(),
                                (1..=3, 5..=6) => "D".to_owned(),
                                (1..=3, 7..=10) => "H".to_owned(),
                                (4..=5, 1..=3) => "H".to_owned(),
                                (4..=5, 4..=6) => "D".to_owned(),
                                (4..=5, 7..=10) => "H".to_owned(),
                                (6, 1..=2) => "H".to_owned(),
                                (6, 3..=6) => "D".to_owned(),
                                (6, 7..=10) => "H".to_owned(),
                                (7, 1) => "H".to_owned(),
                                (7, 2..=6) => "D".to_owned(),
                                (7, 7..=8) => "S".to_owned(),
                                (7, 9..=10) => "H".to_owned(),
                                (8, 6) => "D".to_owned(),
                                (8, _) => "S".to_owned(),
                                (9..=10, _) => "S".to_owned(),
                                (_, _) => unreachable!(),
                            }
                        } else {
                            // Hards (No aces, or aces must be treated as one)
                            input = match (player_total.value, dealer_upcard_value.value) {
                                (4..=8, _) => "H".to_owned(),
                                (9, 3..=6) => "D".to_owned(),
                                (9, _) => "H".to_owned(),
                                (10, 2..=9) => "D".to_owned(),
                                (10, _) => "H".to_owned(),
                                (11, _) => "D".to_owned(),
                                (12, 4..=6) => "S".to_owned(),
                                (12, _) => "H".to_owned(),
                                (13..=16, 2..=6) => "S".to_owned(),
                                (13..=16, _) => "H".to_owned(),
                                (17..=21, _) => "S".to_owned(),
                                (_, _) => unreachable!(),
                            }
                        }
                        println!("Basic strategy: {}", input);
                    } else {
                        io::stdin()
                            .read_line(&mut input)
                            .expect("Failed to read line");
                    }

                    input.make_ascii_uppercase();

                    match input.trim() {
                        "H" => {
                            /* if player_doubled {
                                println!("You can no longer hit on this hand!");
                                continue;
                            } */
                            player_cards.push(deck.pop().unwrap());
                            player_total +=
                                get_blackjack_card_value(&player_cards[player_cards.len() - 1]);

                            println!("Current cards: {:?}, total: {}", player_cards, player_total);

                            if player_total.value > 21 {
                                println!("Player busts. You lose your bet.");
                                player_busted = true;
                                break;
                            }
                        }
                        "S" => break,
                        "D" => {
                            /* if player_doubled {
                                println!("You can no longer double on this hand!");
                                continue;
                            } */
                            player_doubled = true;
                            player_cards.push(deck.pop().unwrap());
                            player_total +=
                                get_blackjack_card_value(&player_cards[player_cards.len() - 1]);

                            println!("Current cards: {:?}, total: {}", player_cards, player_total);

                            if player_total.value > 21 {
                                println!("Player busts. You lose your bet.");
                                player_busted = true;
                                break;
                            }
                            break;
                        }
                        _ => {
                            println!("Invalid action {}, try again.", input.trim());
                        }
                    }
                }

                if !player_busted {
                    // Calculate player hand final numerical value
                    let player_value = (0..=player_total.aces)
                        .map(|i| player_total.value + 10 * i)
                        .filter(|t| *t <= 21)
                        .max()
                        .unwrap();

                    println!(
                        "Player action completed.\nYour cards: {:?} (Total:  {})",
                        player_cards, player_value
                    );

                    let (mut dealer_value, mut dealer_aces_back) =
                        (dealer_total.value, dealer_total.aces);
                    dealer_value += dealer_aces_back * 10;

                    let mut dealer_busted = false;

                    loop {
                        if dealer_value > 21 {
                            if dealer_aces_back > 0 {
                                dealer_aces_back -= 1;
                                dealer_value -= 10;
                            } else {
                                dealer_busted = true;
                                break;
                            }
                        }
                        if (17..=21).contains(&dealer_value) {
                            // Soft 17
                            break;
                        }

                        dealer_cards.push(deck.pop().unwrap());
                        let dealer_add =
                            get_blackjack_card_value(&dealer_cards[dealer_cards.len() - 1]);
                        dealer_value += dealer_add.value + dealer_add.aces * 10;
                        dealer_aces_back += dealer_add.aces;
                    }

                    println!(
                        "Dealer's cards: {:?} (Total: {})",
                        dealer_cards, dealer_value
                    );

                    if dealer_busted {
                        println!("Dealer busts! You win the pot.");
                        round_net_change = if player_doubled { 2.0 } else { 1.0 };
                    } else if dealer_value > player_value {
                        println!(
                            "Dealer {}, player {}. You lose your bet.",
                            dealer_value, player_value
                        );
                        round_net_change = if player_doubled { -2.0 } else { -1.0 };
                    } else if dealer_value == player_value {
                        println!("Dealer {}, player {}. Draw.", dealer_value, player_value);
                    } else {
                        println!(
                            "Dealer {}, player {}. You win the pot.",
                            dealer_value, player_value
                        );
                        round_net_change = if player_doubled { 2.0 } else { 1.0 };
                    }
                } else {
                    round_net_change = if player_doubled { -2.0 } else { -1.0 };
                }
            }
        }

        player_net += round_net_change;
        count_games += 1;
        println!(
            "Net change this round: {round_net_change}, Current overall: {player_net} (over {count_games} rounds)"
        );

        if !auto_run || count_games % 10000 == 0 {
            let mut input = String::new();
            println!("Continue? (Y/N)");
            io::stdin()
                .read_line(&mut input)
                .expect("Failed to read line");

            if input.trim().eq_ignore_ascii_case("n") {
                break;
            }
        }
    }

    println!("\nOverall stats: {player_net} over {count_games} rounds.");
}

fn check_poker_hand(cards: &[PokerCard]) -> PokerHand {
    assert!(cards.len() >= 5);

    fn get_sorted_unique_values(cards: &[&PokerCard]) -> Vec<u8> {
        let mut unique_values = Vec::<u8>::with_capacity(cards.len());
        for card in cards {
            if !unique_values.contains(&card.value.into()) {
                unique_values.push(card.value.into());
            }
        }
        unique_values.sort();
        unique_values
    }

    fn evaluate_hand_of_five(cards: &[&PokerCard]) -> PokerHand {
        assert_eq!(cards.len(), 5);
        let unique_values = get_sorted_unique_values(cards);
        match unique_values.len() {
            5 => {
                // Flushes or straights
                let (mut straight_high, mut is_flush): (Option<Value>, bool) = (None, false);
                if unique_values[4] - unique_values[0] == 4 {
                    straight_high = Some(unique_values[4].into());
                } else if unique_values == [2, 3, 4, 5, 14] {
                    straight_high = Some(5u8.into())
                }

                for suit in SUITS {
                    if cards.iter().filter(|c| c.suit == suit).count() == 5 {
                        is_flush = true;
                    }
                }

                if let Some(straight_high) = straight_high
                    && is_flush
                {
                    if Into::<u8>::into(straight_high) == 14 {
                        // Royal flush
                        return PokerHand::RoyalFlush;
                    }
                    PokerHand::StraightFlush(straight_high)
                } else if let Some(straight_high) = straight_high {
                    PokerHand::Straight(straight_high)
                } else if is_flush {
                    PokerHand::Flush(
                        unique_values[4].into(),
                        unique_values[3].into(),
                        unique_values[2].into(),
                        unique_values[1].into(),
                        unique_values[0].into(),
                    )
                } else {
                    PokerHand::HighCard(
                        unique_values[4].into(),
                        unique_values[3].into(),
                        unique_values[2].into(),
                        unique_values[1].into(),
                        unique_values[0].into(),
                    )
                }
            }
            2 => {
                // Full houses or quads
                let count_first = cards
                    .iter()
                    .filter(|c| Into::<u8>::into(c.value) == unique_values[0])
                    .count();

                match count_first {
                    4 => {
                        // Quads first
                        PokerHand::Quads(unique_values[0].into(), unique_values[1].into())
                    }
                    1 => {
                        // Quads second
                        PokerHand::Quads(unique_values[1].into(), unique_values[0].into())
                    }
                    3 => {
                        // Full house first on second
                        PokerHand::FullHouse(unique_values[0].into(), unique_values[1].into())
                    }
                    2 => {
                        // Full house second on first
                        PokerHand::FullHouse(unique_values[1].into(), unique_values[0].into())
                    }
                    _ => unreachable!(),
                }
            }
            3 => {
                // Two pairs or one trips
                let mut pairs = Vec::with_capacity(2);
                let mut trips = None;
                let mut singulars = Vec::with_capacity(2);
                for value in unique_values {
                    let count = cards
                        .iter()
                        .filter(|c| Into::<u8>::into(c.value) == value)
                        .count();
                    if count == 2 {
                        pairs.push(value);
                    } else if count == 3 {
                        trips = Some(value);
                    } else {
                        singulars.push(value);
                    }
                }

                if let Some(trips) = trips {
                    return PokerHand::Trips(
                        trips.into(),
                        singulars[1].into(),
                        singulars[0].into(),
                    );
                }
                PokerHand::TwoPair(pairs[1].into(), pairs[0].into(), singulars[0].into())
            }
            4 => {
                // One pair
                let mut double = None;
                let mut singulars = Vec::with_capacity(4);
                for value in unique_values {
                    let count = cards
                        .iter()
                        .filter(|c| Into::<u8>::into(c.value) == value)
                        .count();
                    if count == 2 {
                        double = Some(value);
                    } else {
                        singulars.push(value);
                    }
                }
                PokerHand::OnePair(
                    double.unwrap().into(),
                    singulars[2].into(),
                    singulars[1].into(),
                    singulars[0].into(),
                )
            }
            _ => unreachable!(),
        }
    }

    let mut best_hand = (
        PokerHand::HighCard(Value::Two, Value::Two, Value::Two, Value::Two, Value::Two),
        0,
    );

    for combo in cards.iter().combinations(5) {
        let new_hand = evaluate_hand_of_five(&combo);
        let new_hand_value = get_poker_hand_value(&new_hand);

        if new_hand_value > best_hand.1 {
            best_hand = (new_hand, new_hand_value);
        }
    }

    best_hand.0
}

fn evaluate_holdem_hand(
    player_cards: &[PokerCard],
    community_cards: &[PokerCard],
) -> (PokerHand, u32) {
    assert_eq!(player_cards.len(), 2);
    assert_eq!(community_cards.len(), 5);

    let cards = player_cards
        .iter()
        .chain(community_cards)
        .cloned()
        .collect::<Vec<PokerCard>>();

    let hand = check_poker_hand(&cards);
    let value = get_poker_hand_value(&hand);

    (hand, value)
}

fn run_poker(num_players: u8, auto_run: bool) {
    let mut rng = rand::rng();

    let mut win_count = vec![0f64; num_players as usize];

    loop {
        let mut deck = Vec::from(FULL_DECK);
        deck.shuffle(&mut rng);

        let mut player_cards = Vec::<Vec<PokerCard>>::with_capacity(num_players as usize);

        // Deal Cards: Actual player is player 0
        for _ in 0..(num_players as usize) {
            player_cards.push(vec![deck.pop().unwrap(), deck.pop().unwrap()]);
        }
        println!("Your cards: {:?}", player_cards[0]);

        let mut folded = false;

        if !auto_run {
            println!("Fold? (Y/N)");
            let mut input = String::new();
            io::stdin()
                .read_line(&mut input)
                .expect("Failed to read line");

            folded = input.trim().eq_ignore_ascii_case("y");
        }

        let community_cards = vec![
            deck.pop().unwrap(),
            deck.pop().unwrap(),
            deck.pop().unwrap(),
            deck.pop().unwrap(),
            deck.pop().unwrap(),
        ];

        println!("Community cards: {:?}", community_cards);

        if !auto_run && !folded {
            println!("Fold? (Y/N)");
            let mut input = String::new();
            io::stdin()
                .read_line(&mut input)
                .expect("Failed to read line");

            folded = input.trim().eq_ignore_ascii_case("y");
        }

        println!("Player cards:");
        for (i, player_cards) in player_cards.iter().enumerate() {
            println!("#{i}: {:?}", player_cards);
        }

        let mut winner: (Vec<u8>, PokerHand, u32) = (
            vec![num_players],
            PokerHand::HighCard(Value::Two, Value::Two, Value::Two, Value::Two, Value::Two),
            0,
        );

        println!("Results:");
        for (i, player_cards) in player_cards.iter().enumerate() {
            let (hand, val) = evaluate_holdem_hand(player_cards, &community_cards);
            println!("#{i}: {}, {} pts", hand, val);

            if val > winner.2 {
                winner = (vec![i as u8], hand, val);
            } else if val == winner.2 {
                winner.0.push(i as u8);
            }
        }

        println!("Player #{:?} wins with {}.", winner.0, winner.1);

        // Split pot counts as 1/k win
        for player in &winner.0 {
            win_count[*player as usize] += 1.0 / (winner.0.len() as f64);
        }
        println!("Win records: {:?}", win_count);

        /* test */
        if winner.1 == PokerHand::RoyalFlush {
            let mut input = String::new();
            io::stdin()
                .read_line(&mut input)
                .expect("Failed to read line");
        }

        if winner.0.contains(&0) && !folded {
            println!("Congratulations! You win the pot.");
        } else if winner.0.contains(&0) && folded {
            println!("Oops! Wrong fold!");
        } else if winner.0.contains(&0) && !folded {
            println!("Oops! Wrong bet!");
        } else if !winner.0.contains(&0) && folded {
            println!("Correct fold! Well done!");
        }

        if !auto_run {
            println!("Run again? (Y/N)");
            let mut input = String::new();
            io::stdin()
                .read_line(&mut input)
                .expect("Failed to read line");

            if input.trim().eq_ignore_ascii_case("n") {
                break;
            }
        }
    }
}

fn main() {
    loop {
        println!(
            "Enter 2-8 for poker (No. of players), Enter 11-16 for blackjack (No. of decks + 10)"
        );

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let option = input.trim().parse::<u8>().unwrap();
        input.clear();

        println!("Autorun? (Y/N)");

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let auto_run = input.trim().eq_ignore_ascii_case("y");

        if (11..=16).contains(&option) {
            run_blackjack(option - 10, auto_run);
        } else if (2..=8).contains(&option) {
            run_poker(option, auto_run);
        } else {
            eprintln!("Error: Invalid option {option}");
        }
    }
}
