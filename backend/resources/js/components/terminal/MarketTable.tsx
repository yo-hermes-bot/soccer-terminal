import { Link } from '@inertiajs/react';

import type { Market } from '../../terminal/types';

interface Props {
    markets: Market[];
}

function formatEndsAt(endsAt: string | null): string {
    if (!endsAt) {
        return '—';
    }

    const date = new Date(endsAt);

    return Number.isNaN(date.getTime()) ? endsAt : date.toLocaleString();
}

function formatPrice(price: number | null): string {
    return price === null ? '—' : `${Math.round(price * 100)}%`;
}

export default function MarketTable({ markets }: Props) {
    if (markets.length === 0) {
        return (
            <div className="rounded border border-zinc-800 bg-zinc-900 px-4 py-8 text-center text-sm text-zinc-400">
                No soccer markets found.
            </div>
        );
    }

    return (
        <div className="overflow-x-auto rounded border border-zinc-800 bg-zinc-900">
            <table className="min-w-full text-sm">
                <thead>
                    <tr className="border-b border-zinc-800 text-left text-xs uppercase tracking-wide text-zinc-400">
                        <th className="px-4 py-3 font-medium">Venue</th>
                        <th className="px-4 py-3 font-medium">Market</th>
                        <th className="px-4 py-3 font-medium">Competition</th>
                        <th className="px-4 py-3 font-medium">Ends</th>
                        <th className="px-4 py-3 font-medium">Outcomes</th>
                    </tr>
                </thead>
                <tbody>
                    {markets.map((market) => (
                        <tr key={`${market.venue}:${market.id}`} className="border-b border-zinc-800 last:border-0">
                            <td className="px-4 py-3">
                                <span className="rounded border border-zinc-700 bg-zinc-800 px-2 py-0.5 font-mono text-xs text-zinc-200">
                                    {market.venue}
                                </span>
                            </td>
                            <td className="px-4 py-3 font-medium text-zinc-100">{market.title}</td>
                            <td className="px-4 py-3 text-zinc-400">{market.competition ?? '—'}</td>
                            <td className="whitespace-nowrap px-4 py-3 text-zinc-400">{formatEndsAt(market.endsAt)}</td>
                            <td className="px-4 py-3">
                                <div className="flex flex-wrap gap-1.5">
                                    {market.outcomes.map((outcome) => (
                                        <Link
                                            key={outcome.id}
                                            href={`/trade?venue=${encodeURIComponent(market.venue)}&market=${encodeURIComponent(market.id)}&outcome=${encodeURIComponent(outcome.id)}`}
                                            className="rounded border border-zinc-700 bg-zinc-950 px-2 py-1 font-mono text-xs text-zinc-200 transition hover:border-zinc-500 hover:text-white"
                                        >
                                            {outcome.label} {formatPrice(outcome.price)}
                                        </Link>
                                    ))}
                                </div>
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </div>
    );
}
