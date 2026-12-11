export interface MarketOutcome {
    id: string;
    label: string;
    price: number | null;
}

export interface Market {
    venue: string;
    id: string;
    title: string;
    competition: string | null;
    endsAt: string | null;
    volume: number | null;
    liquidity: number | null;
    outcomes: MarketOutcome[];
}

export interface Level {
    price: number;
    size: number;
}

export interface OrderBook {
    venue: string;
    outcomeId: string;
    bids: Level[];
    asks: Level[];
}

export interface Position {
    venue: string;
    marketId: string;
    title: string;
    outcome: string;
    size: number;
    avgPrice: number | null;
    currentPrice: number | null;
    value: number | null;
    pnl: number | null;
    isSoccer: boolean;
}

export interface Trade {
    venue: string;
    title: string;
    outcome: string;
    side: string;
    price: number | null;
    size: number;
    timestampMs: number;
    txHash: string | null;
    isSoccer: boolean;
}
