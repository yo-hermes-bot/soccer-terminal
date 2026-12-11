import { useState } from 'react';
import type { FormEvent } from 'react';

import { shortAddress } from '../../terminal/wallet';

interface Props {
    address: string;
    onConnect: () => void | Promise<void>;
    onSetAddress: (address: string) => boolean;
}

export default function WalletConnect({ address, onConnect, onSetAddress }: Props) {
    const [pasted, setPasted] = useState('');
    const [error, setError] = useState<string | null>(null);

    const handleConnect = async (): Promise<void> => {
        try {
            await onConnect();
            setError(null);
        } catch (err) {
            setError(err instanceof Error ? err.message : 'Failed to connect wallet.');
        }
    };

    const handleSubmit = (event: FormEvent<HTMLFormElement>): void => {
        event.preventDefault();

        if (!onSetAddress(pasted.trim())) {
            setError('Invalid Ethereum address.');
            return;
        }

        setError(null);
        setPasted('');
    };

    return (
        <div className="flex flex-col items-start gap-1 sm:items-end">
            <div className="flex flex-wrap items-center gap-2">
                {address && (
                    <span className="font-mono text-sm text-zinc-300" title={address}>
                        {shortAddress(address)}
                    </span>
                )}
                <button
                    type="button"
                    onClick={() => void handleConnect()}
                    className="rounded border border-zinc-700 bg-zinc-800 px-3 py-1.5 text-sm font-medium text-zinc-100 transition hover:bg-zinc-700"
                >
                    Connect wallet
                </button>
                <form onSubmit={handleSubmit} className="flex items-center gap-2">
                    <input
                        type="text"
                        value={pasted}
                        onChange={(event) => setPasted(event.target.value)}
                        placeholder="0x… wallet address"
                        aria-label="Wallet address"
                        className="w-44 rounded border border-zinc-700 bg-zinc-950 px-2 py-1.5 font-mono text-sm text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-500 focus:outline-none"
                    />
                    <button
                        type="submit"
                        className="rounded border border-zinc-700 bg-zinc-800 px-3 py-1.5 text-sm font-medium text-zinc-100 transition hover:bg-zinc-700"
                    >
                        Apply
                    </button>
                </form>
            </div>
            {error && (
                <p role="alert" className="text-xs text-red-400">
                    {error}
                </p>
            )}
        </div>
    );
}
