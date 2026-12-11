import PositionsTable from '../../components/terminal/PositionsTable';
import TerminalLayout from '../../components/terminal/TerminalLayout';
import type { Position } from '../../terminal/types';

interface Props {
    positions: Position[];
    venueErrors: string[];
    address: string;
}

export default function Positions({ positions, venueErrors, address }: Props) {
    return (
        <TerminalLayout address={address} venueErrors={venueErrors}>
            <section className="space-y-4">
                <div>
                    <h1 className="text-xl font-semibold text-white">Positions</h1>
                    <p className="mt-1 text-sm text-zinc-400">Open positions for the connected wallet.</p>
                </div>
                <PositionsTable positions={positions} />
            </section>
        </TerminalLayout>
    );
}
