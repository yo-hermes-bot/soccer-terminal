import { useState } from 'react';

import type { Position } from '../../terminal/types';

interface Props {
    positions: Position[];
}

function formatNumber(value: number | null, digits = 4): string {
    return value === null ? '—' : value.toFixed(digits);
}

function formatPnl(pnl: number | null): string {
    if (pnl === null) {
        return '—';
    }

    return `${pnl > 0 ? '+' : ''}${pnl.toFixed(2)}`;
}

export default function PositionsTable({ positions }: Props) {
    const [soccerOnly, setSoccerOnly] = useState(true);
    const visible = positions.filter((position) => !soccerOnly || position.isSoccer);

    return (
        <section className="space-y-3">
            <label className="flex items-center gap-2 text-sm text-zinc-300">
                <input
                    type="checkbox"
                    checked={soccerOnly}
                    onChange={(event) => setSoccerOnly(event.target.checked)}
                    className="size-4 rounded border-zinc-700 bg-zinc-950 accent-green-500"
                />
                Soccer only
            </label>

            {visible.length === 0 ? (
                <div className="rounded border border-zinc-800 bg-zinc-900 px-4 py-8 text-center text-sm text-zinc-400">
                    {positions.length === 0
                        ? 'No positions found. Polymarket keys positions by proxy wallet, so this wallet may return no Polymarket positions.'
                        : 'No positions match the current filter.'}
                </div>
            ) : (
                <div className="overflow-x-auto rounded border border-zinc-800 bg-zinc-900">
                    <table className="min-w-full text-sm">
                        <thead>
                            <tr className="border-b border-zinc-800 text-left text-xs uppercase tracking-wide text-zinc-400">
                                <th className="px-4 py-3 font-medium">Venue</th>
                                <th className="px-4 py-3 font-medium">Title</th>
                                <th className="px-4 py-3 font-medium">Outcome</th>
                                <th className="px-4 py-3 text-right font-medium">Size</th>
                                <th className="px-4 py-3 text-right font-medium">Avg</th>
                                <th className="px-4 py-3 text-right font-medium">Current</th>
                                <th className="px-4 py-3 text-right font-medium">Value</th>
                                <th className="px-4 py-3 text-right font-medium">P&amp;L</th>
                            </tr>
                        </thead>
                        <tbody>
                            {visible.map((position) => (
                                <tr
                                    key={`${position.venue}:${position.marketId}:${position.outcome}`}
                                    className="border-b border-zinc-800 last:border-0"
                                >
                                    <td className="px-4 py-3">
                                        <span className="rounded border border-zinc-700 bg-zinc-800 px-2 py-0.5 font-mono text-xs text-zinc-200">
                                            {position.venue}
                                        </span>
                                    </td>
                                    <td className="px-4 py-3 font-medium text-zinc-100">{position.title}</td>
                                    <td className="px-4 py-3 text-zinc-300">{position.outcome}</td>
                                    <td className="px-4 py-3 text-right font-mono tabular-nums text-zinc-200">
                                        {formatNumber(position.size, 2)}
                                    </td>
                                    <td className="px-4 py-3 text-right font-mono tabular-nums text-zinc-300">
                                        {formatNumber(position.avgPrice)}
                                    </td>
                                    <td className="px-4 py-3 text-right font-mono tabular-nums text-zinc-300">
                                        {formatNumber(position.currentPrice)}
                                    </td>
                                    <td className="px-4 py-3 text-right font-mono tabular-nums text-zinc-200">
                                        {formatNumber(position.value, 2)}
                                    </td>
                                    <td
                                        className={`px-4 py-3 text-right font-mono tabular-nums ${
                                            position.pnl === null
                                                ? 'text-zinc-400'
                                                : position.pnl >= 0
                                                  ? 'text-green-400'
                                                  : 'text-red-400'
                                        }`}
                                    >
                                        {formatPnl(position.pnl)}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            <p className="text-xs text-zinc-500">
                HIP-4 settled markets drop from live metadata so older settled fills may show as non-soccer.
            </p>
        </section>
    );
}
