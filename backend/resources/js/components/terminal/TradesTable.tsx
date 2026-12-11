import { useState } from 'react';

import type { Trade } from '../../terminal/types';

interface Props {
    trades: Trade[];
}

function formatPrice(price: number | null): string {
    return price === null ? '—' : price.toFixed(4);
}

function truncateTx(txHash: string | null): string {
    if (!txHash) {
        return '—';
    }

    return txHash.length > 18 ? `${txHash.slice(0, 10)}…${txHash.slice(-6)}` : txHash;
}

function sideClass(side: string): string {
    const normalized = side.toLowerCase();

    if (normalized.includes('buy') || normalized.includes('bid')) {
        return 'text-green-400';
    }

    if (normalized.includes('sell') || normalized.includes('ask')) {
        return 'text-red-400';
    }

    return 'text-zinc-200';
}

export default function TradesTable({ trades }: Props) {
    const [soccerOnly, setSoccerOnly] = useState(true);
    const soccerCount = trades.filter((trade) => trade.isSoccer).length;
    const visible = trades.filter((trade) => !soccerOnly || trade.isSoccer);

    return (
        <section className="space-y-3">
            <div className="flex items-center gap-3">
                <label className="flex items-center gap-2 text-sm text-zinc-300">
                    <input
                        type="checkbox"
                        checked={soccerOnly}
                        onChange={(event) => setSoccerOnly(event.target.checked)}
                        className="size-4 rounded border-zinc-700 bg-zinc-950 accent-green-500"
                    />
                    Soccer only
                </label>
                <span className="text-sm text-zinc-500">
                    {soccerCount} soccer · {trades.length} total
                </span>
            </div>

            {visible.length === 0 ? (
                <div className="rounded border border-zinc-800 bg-zinc-900 px-4 py-8 text-center text-sm text-zinc-400">
                    {trades.length === 0 ? 'No trades found.' : 'No trades match the current filter.'}
                </div>
            ) : (
                <div className="overflow-x-auto rounded border border-zinc-800 bg-zinc-900">
                    <table className="min-w-full text-sm">
                        <thead>
                            <tr className="border-b border-zinc-800 text-left text-xs uppercase tracking-wide text-zinc-400">
                                <th className="px-4 py-3 font-medium">Time</th>
                                <th className="px-4 py-3 font-medium">Venue</th>
                                <th className="px-4 py-3 font-medium">Title</th>
                                <th className="px-4 py-3 font-medium">Outcome</th>
                                <th className="px-4 py-3 font-medium">Side</th>
                                <th className="px-4 py-3 text-right font-medium">Price</th>
                                <th className="px-4 py-3 text-right font-medium">Size</th>
                                <th className="px-4 py-3 font-medium">Tx</th>
                            </tr>
                        </thead>
                        <tbody>
                            {visible.map((trade, index) => (
                                <tr
                                    key={`${trade.timestampMs}:${trade.txHash ?? ''}:${index}`}
                                    className="border-b border-zinc-800 last:border-0"
                                >
                                    <td className="whitespace-nowrap px-4 py-3 text-zinc-400">
                                        {new Date(trade.timestampMs).toLocaleString()}
                                    </td>
                                    <td className="px-4 py-3">
                                        <span className="rounded border border-zinc-700 bg-zinc-800 px-2 py-0.5 font-mono text-xs text-zinc-200">
                                            {trade.venue}
                                        </span>
                                    </td>
                                    <td className="px-4 py-3 font-medium text-zinc-100">{trade.title}</td>
                                    <td className="px-4 py-3 text-zinc-300">{trade.outcome}</td>
                                    <td className={`px-4 py-3 font-medium ${sideClass(trade.side)}`}>{trade.side}</td>
                                    <td className="px-4 py-3 text-right font-mono tabular-nums text-zinc-200">
                                        {formatPrice(trade.price)}
                                    </td>
                                    <td className="px-4 py-3 text-right font-mono tabular-nums text-zinc-200">
                                        {trade.size.toFixed(2)}
                                    </td>
                                    <td
                                        className="px-4 py-3 font-mono text-xs text-zinc-400"
                                        title={trade.txHash ?? undefined}
                                    >
                                        {truncateTx(trade.txHash)}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </section>
    );
}
