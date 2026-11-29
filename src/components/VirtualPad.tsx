import { type RefObject, useEffect, useState } from 'react';
import { useTranslations } from 'use-intl';
import { Button } from '../game/input';
import { touchInput } from '../game/touch';

interface Props {
  root: RefObject<HTMLElement | null>;
  onHelp?: () => void;
}

export function VirtualPad({ root, onHelp }: Props) {
  const t = useTranslations('help');
  const [bits, setBits] = useState(0);

  useEffect(() => {
    const el = root.current;
    if (!el) return;
    const detach = touchInput.attach(el);
    const unsubscribe = touchInput.subscribe(setBits);
    return () => {
      unsubscribe();
      detach();
    };
  }, [root]);

  const on = (bit: number) => (bits & bit ? ' on' : '');

  return (
    <>
      <div className="pad-dpad" data-pad="dpad">
        <div className="dpad-cross">
          <div className={`dpad-arm up${on(Button.Up)}`} />
          <div className={`dpad-arm down${on(Button.Down)}`} />
          <div className={`dpad-arm left${on(Button.Left)}`} />
          <div className={`dpad-arm right${on(Button.Right)}`} />
        </div>
      </div>
      <div className="pad-face">
        <PadButton bit={Button.A} label="A" className="face face-a" on={on} />
        <PadButton bit={Button.B} label="B" className="face face-b" on={on} />
      </div>
      <PadButton bit={Button.Start} label="START" className="pad-start" on={on} />
      {onHelp && (
        <button type="button" className="pad-help" aria-label={t('open')} onClick={onHelp}>
          ?
        </button>
      )}
    </>
  );
}

function PadButton({
  bit,
  label,
  className,
  on,
}: {
  bit: number;
  label: string;
  className: string;
  on: (bit: number) => string;
}) {
  return (
    <div className={`pad-btn ${className}${on(bit)}`} data-bit={bit}>
      <span>{label}</span>
    </div>
  );
}
