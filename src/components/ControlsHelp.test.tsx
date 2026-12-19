import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { I18nProvider } from '../i18n/I18nProvider';
import { ControlsHelp } from './ControlsHelp';

describe('ControlsHelp', () => {
  const renderHelp = (layout: 'desk' | 'touch') =>
    render(
      <I18nProvider locale="en">
        <ControlsHelp layout={layout} onClose={vi.fn()} />
      </I18nProvider>,
    );

  beforeEach(() => {
    document.head.innerHTML = '<meta property="og:url" content="https://example.com/">';
  });
  afterEach(cleanup);
  it('shows key names in the desk layout and hides them in the touch layout', () => {
    const desk = renderHelp('desk');
    expect(screen.getByText('Arrow keys / WASD')).toBeTruthy();
    desk.unmount();

    renderHelp('touch');
    expect(screen.queryByText('Arrow keys / WASD')).toBeNull();
  });

  it('shows Tell a friend only in the touch layout', () => {
    const desk = renderHelp('desk');
    expect(screen.queryByText('Tell a friend')).toBeNull();
    desk.unmount();

    renderHelp('touch');
    expect(screen.getByText('Tell a friend')).toBeTruthy();
  });
});
