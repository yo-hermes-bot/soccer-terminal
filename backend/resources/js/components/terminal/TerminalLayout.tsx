import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { useWallet } from '../../terminal/hooks/useWallet';
import WalletConnect from './WalletConnect';

interface Props {
    address: string;
    venueErrors: string[];
    children: ReactNode;
}

const NAV_ITEMS = [
    { href: '/', label: 'Markets' },
    { href: '/trade', label: 'Trade' },
    { href: '/positions', label: 'Positions' },
    { href: '/trades', label: 'Trades' },
];

export default function TerminalLayout({ address, venueErrors, children }: Props) {
    const wallet = useWallet(address);
    const page = usePage();
    const path = page.url.split('?')[0] || '/';

    const isActive = (href: string): boolean =>
        href === '/' ? path === '/' : path === href || path.startsWith(`${href}/`);

    return (
        <div className="min-h-screen bg-zinc-950 text-zinc-100">
            <header className="border-b border-zinc-800 bg-zinc-900">
                <div className="mx-auto flex max-w-7xl flex-wrap items-center justify-between gap-4 px-4 py-4">
                    <div className="flex flex-wrap items-center gap-6">
                        <Link href="/" className="text-lg font-semibold tracking-tight text-white">
                            Soccer Terminal
                        </Link>
                        <nav className="flex items-center gap-1" aria-label="Terminal">
                            {NAV_ITEMS.map((item) => (
                                <Link
                                    key={item.href}
                                    href={item.href}
                                    className={
                                        isActive(item.href)
                                            ? 'rounded bg-zinc-800 px-3 py-1.5 text-sm font-medium text-white'
                                            : 'rounded px-3 py-1.5 text-sm text-zinc-400 transition hover:bg-zinc-800 hover:text-zinc-100'
                                    }
                                >
                                    {item.label}
                                </Link>
                            ))}
                        </nav>
                    </div>
                    <WalletConnect
                        address={wallet.address}
                        onConnect={wallet.connect}
                        onSetAddress={wallet.setAddress}
                    />
                </div>
            </header>

            <main className="mx-auto max-w-7xl space-y-6 px-4 py-6">
                {venueErrors.length > 0 && (
                    <div className="rounded border border-red-900 bg-red-950/40 px-4 py-3 text-sm text-red-200">
                        <p className="font-medium">Some venues returned errors:</p>
                        <ul className="mt-1 list-inside list-disc space-y-1">
                            {venueErrors.map((venueError, index) => (
                                <li key={`${index}-${venueError}`}>{venueError}</li>
                            ))}
                        </ul>
                    </div>
                )}
                {children}
            </main>
        </div>
    );
}
