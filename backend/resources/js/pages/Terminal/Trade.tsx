import { router } from '@inertiajs/react';
import { useState } from 'react';

import OrderBookTable from '../../components/terminal/OrderBookTable';
import TerminalLayout from '../../components/terminal/TerminalLayout';
import { useOrderBook } from '../../terminal/hooks/useOrderBook';
import type { Market, OrderBook } from '../../terminal/types';

interface Props {
    markets: Market[];
    venueErrors: string[];
    address: string;
    selectedVenue: string;
    selectedMarketId: string;
    selectedOutcomeId: string | null;
    initialBook: OrderBook | null;
}

export default function Trade({
    markets,
    venueErrors,
    address,
    selectedVenue,
    selectedMarketId,
    selectedOutcomeId,
    initialBook,
}: Props) {
    const [side, setSide] = useState<'buy' | 'sell'>('buy');
    const [amount, setAmount] = useState('');

    const selectedMarket =
        markets.find((market) => market.venue === selectedVenue && market.id === selectedMarketId) ??
        markets.find((market) => market.id === selectedMarketId) ??
        markets[0];

    const { book, error, updatedAt } = useOrderBook(selectedVenue, selectedOutcomeId, initialBook);

    const handleMarketChange = (value: string): void => {
        const separator = value.indexOf(':');
        const venue = separator >= 0 ? value.slice(0, separator) : value;
        const market = separator >= 0 ? value.slice(separator + 1) : '';
        const nextMarket = markets.find((candidate) => candidate.venue === venue && candidate.id === market);
        const outcome = nextMarket?.outcomes[0]?.id ?? null;

        router.get('/trade', { venue, market, outcome }, { preserveScroll: true });
    };

    const handleOutcomeChange = (outcome: string): void => {
        if (!selectedMarket) {
            return;
        }

        router.get(
            '/trade',
            { venue: selectedMarket.venue, market: selectedMarket.id, outcome },
            { preserveScroll: true },
        );
    };

    const bestBid = book && book.bids.length > 0 ? Math.max(...book.bids.map((level) => level.price)) : null;
    const bestAsk = book && book.asks.length > 0 ? Math.min(...book.asks.map((level) => level.price)) : null;
    const referencePrice = side === 'buy' ? bestAsk : bestBid;

    const amountValue = Number(amount);
    const estimatedShares =
        Number.isFinite(amountValue) && amountValue > 0 && referencePrice !== null && referencePrice > 0
            ? amountValue / referencePrice
            : null;

    return (
        <TerminalLayout address={address} venueErrors={venueErrors}>
            <section className="space-y-4">
                <div>
                    <h1 className="text-xl font-semibold text-white">Trade</h1>
                    <p className="mt-1 text-sm text-zinc-400">Polled order book for the selected outcome.</p>
                </div>

                <div className="flex flex-col gap-4 rounded border border-zinc-800 bg-zinc-900 px-4 py-4 lg:flex-row lg:items-end">
                    <label className="flex flex-1 flex-col gap-1.5 text-sm text-zinc-300">
                        Market
                        <select
                            value={selectedMarket ? `${selectedMarket.venue}:${selectedMarket.id}` : ''}
                            onChange={(event) => handleMarketChange(event.target.value)}
                            className="rounded border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-zinc-500 focus:outline-none"
                        >
                            {markets.map((market) => (
                                <option key={`${market.venue}:${market.id}`} value={`${market.venue}:${market.id}`}>
                                    {market.title} ({market.venue})
                                </option>
                            ))}
                        </select>
                    </label>

                    {selectedMarket && (
                        <div className="flex flex-wrap items-center gap-1.5">
                            {selectedMarket.outcomes.map((outcome) => (
                                <button
                                    key={outcome.id}
                                    type="button"
                                    onClick={() => handleOutcomeChange(outcome.id)}
                                    className={
                                        outcome.id === selectedOutcomeId
                                            ? 'rounded border border-green-600 bg-green-950 px-3 py-2 text-sm font-medium text-green-300'
                                            : 'rounded border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-300 transition hover:border-zinc-500 hover:text-white'
                                    }
                                >
                                    {outcome.label}
                                    {outcome.price !== null ? ` · ${Math.round(outcome.price * 100)}%` : ''}
                                </button>
                            ))}
                        </div>
                    )}
                </div>

                {selectedMarket && (
                    <p className="text-sm text-zinc-400">
                        <span className="font-medium text-zinc-200">{selectedMarket.title}</span>
                        {selectedMarket.competition ? ` · ${selectedMarket.competition}` : ''}
                    </p>
                )}

                <div className="grid items-start gap-4 xl:grid-cols-[1fr_320px]">
                    <OrderBookTable book={book} error={error} updatedAt={updatedAt} />

                    <aside className="space-y-4 rounded border border-zinc-800 bg-zinc-900 px-4 py-4">
                        <h2 className="text-sm font-medium uppercase tracking-wide text-zinc-400">Order ticket</h2>

                        <div className="grid grid-cols-2 gap-1 rounded border border-zinc-800 bg-zinc-950 p-1">
                            <button
                                type="button"
                                onClick={() => setSide('buy')}
                                className={
                                    side === 'buy'
                                        ? 'rounded bg-green-600 px-3 py-1.5 text-sm font-medium text-white'
                                        : 'rounded px-3 py-1.5 text-sm text-zinc-400 transition hover:text-zinc-100'
                                }
                            >
                                Buy
                            </button>
                            <button
                                type="button"
                                onClick={() => setSide('sell')}
                                className={
                                    side === 'sell'
                                        ? 'rounded bg-red-600 px-3 py-1.5 text-sm font-medium text-white'
                                        : 'rounded px-3 py-1.5 text-sm text-zinc-400 transition hover:text-zinc-100'
                                }
                            >
                                Sell
                            </button>
                        </div>

                        <label className="flex flex-col gap-1.5 text-sm text-zinc-300">
                            Amount (USDC)
                            <input
                                type="number"
                                min="0"
                                step="any"
                                value={amount}
                                onChange={(event) => setAmount(event.target.value)}
                                placeholder="0.00"
                                className="rounded border border-zinc-700 bg-zinc-950 px-3 py-2 font-mono text-sm tabular-nums text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-500 focus:outline-none"
                            />
                        </label>

                        <dl className="space-y-2 text-sm">
                            <div className="flex items-center justify-between">
                                <dt className="text-zinc-500">{side === 'buy' ? 'Best ask' : 'Best bid'}</dt>
                                <dd className="font-mono tabular-nums text-zinc-200">
                                    {referencePrice === null ? '—' : referencePrice.toFixed(4)}
                                </dd>
                            </div>
                            <div className="flex items-center justify-between">
                                <dt className="text-zinc-500">Est. shares</dt>
                                <dd className="font-mono tabular-nums text-zinc-200">
                                    {estimatedShares === null ? '—' : estimatedShares.toFixed(2)}
                                </dd>
                            </div>
                        </dl>

                        <button
                            type="button"
                            disabled
                            className="w-full cursor-not-allowed rounded border border-zinc-700 bg-zinc-800 px-3 py-2 text-sm font-medium text-zinc-400 opacity-60"
                        >
                            Place order
                        </button>
                        <p className="text-xs text-zinc-500">Read-only v1 — order signing is not enabled.</p>
                    </aside>
                </div>
            </section>
        </TerminalLayout>
    );
}
