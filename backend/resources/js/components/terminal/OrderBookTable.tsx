import type { Level, OrderBook } from '../../terminal/types';

interface Props {
    book: OrderBook | null;
    error: string | null;
    updatedAt: Date | null;
}

function formatPrice(price: number | null): string {
    return price === null ? '—' : price.toFixed(4);
}

function formatSize(size: number): string {
    return size.toFixed(2);
}

function BookSide({ title, levels, className }: { title: string; levels: Level[]; className: string }) {
    return (
        <div className="overflow-hidden rounded border border-zinc-800 bg-zinc-900">
            <h3 className="border-b border-zinc-800 px-4 py-2 text-xs font-medium uppercase tracking-wide text-zinc-400">
                {title}
            </h3>
            {levels.length === 0 ? (
                <p className="px-4 py-6 text-sm text-zinc-500">No levels.</p>
            ) : (
                <table className="min-w-full text-sm">
                    <thead>
                        <tr className="border-b border-zinc-800 text-left text-xs uppercase tracking-wide text-zinc-500">
                            <th className="px-4 py-2 font-medium">Price</th>
                            <th className="px-4 py-2 text-right font-medium">Size</th>
                        </tr>
                    </thead>
                    <tbody>
                        {levels.map((level, index) => (
                            <tr key={`${level.price}-${index}`} className="border-b border-zinc-800 last:border-0">
                                <td className={`px-4 py-2 font-mono tabular-nums ${className}`}>
                                    {formatPrice(level.price)}
                                </td>
                                <td className="px-4 py-2 text-right font-mono tabular-nums text-zinc-200">
                                    {formatSize(level.size)}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            )}
        </div>
    );
}

export default function OrderBookTable({ book, error, updatedAt }: Props) {
    if (!book) {
        return (
            <div className="rounded border border-zinc-800 bg-zinc-900 px-4 py-8 text-center text-sm text-zinc-400">
                {error ?? 'Select a market outcome to view the order book.'}
            </div>
        );
    }

    const bids = [...book.bids].sort((a, b) => b.price - a.price);
    const asks = [...book.asks].sort((a, b) => a.price - b.price);

    const bestBid = bids[0]?.price ?? null;
    const bestAsk = asks[0]?.price ?? null;
    const spread = bestBid !== null && bestAsk !== null ? bestAsk - bestBid : null;
    const mid = bestBid !== null && bestAsk !== null ? (bestBid + bestAsk) / 2 : null;

    const summary: { label: string; value: string }[] = [
        { label: 'Best bid', value: formatPrice(bestBid) },
        { label: 'Best ask', value: formatPrice(bestAsk) },
        { label: 'Spread', value: formatPrice(spread) },
        { label: 'Mid', value: formatPrice(mid) },
        { label: 'Updated', value: updatedAt ? updatedAt.toLocaleTimeString() : '—' },
    ];

    return (
        <section className="space-y-4">
            {error && (
                <p role="alert" className="rounded border border-red-900 bg-red-950/40 px-4 py-3 text-sm text-red-200">
                    {error}
                </p>
            )}
            <dl className="grid grid-cols-2 gap-3 sm:grid-cols-5">
                {summary.map((item) => (
                    <div key={item.label} className="rounded border border-zinc-800 bg-zinc-900 px-4 py-3">
                        <dt className="text-xs uppercase tracking-wide text-zinc-500">{item.label}</dt>
                        <dd className="mt-1 font-mono text-base tabular-nums text-zinc-100">{item.value}</dd>
                    </div>
                ))}
            </dl>
            <div className="grid gap-4 md:grid-cols-2">
                <BookSide title="Bids" levels={bids} className="text-green-400" />
                <BookSide title="Asks" levels={asks} className="text-red-400" />
            </div>
        </section>
    );
}
