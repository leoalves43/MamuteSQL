<script lang="ts">
  import { onMount } from 'svelte';
  import logoUrl from '../../assets/logo.svg';
  import { t } from './i18n/index.svelte';

  interface Props {
    /** Called once the fade-out has finished so the parent can unmount the splash. */
    ondone: () => void;
  }
  let { ondone }: Props = $props();

  // The app maps its window in ~200 ms, which would flash the splash too briefly to read it.
  const MIN_VISIBLE_MS = 1300;
  const FADE_MS = 350;
  let leaving = $state(false);

  onMount(() => {
    const hide = setTimeout(() => (leaving = true), MIN_VISIBLE_MS);
    const done = setTimeout(ondone, MIN_VISIBLE_MS + FADE_MS);
    return () => {
      clearTimeout(hide);
      clearTimeout(done);
    };
  });
</script>

<div class="splash" class:leaving role="status" aria-label={t('splash.loading')}>
  <img src={logoUrl} alt="" width="168" height="168" />
  <h1>MamuteSQL</h1>
  <p>{t('splash.tagline')}</p>
  <span class="bar" aria-hidden="true"></span>
</div>

<style>
  .splash {
    position: fixed;
    inset: 0;
    z-index: 10;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-3);
    background: var(--cor-pagina);
    opacity: 1;
    transition: opacity 350ms ease;
  }
  .splash.leaving {
    opacity: 0;
    pointer-events: none;
  }
  img {
    animation: rise 600ms ease both;
  }
  h1 {
    margin: 0;
    font-size: 28px;
    letter-spacing: 0.02em;
    background: var(--gradiente-marca);
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
  }
  p {
    margin: 0;
    color: var(--cor-texto-suave);
  }
  .bar {
    width: 160px;
    height: 3px;
    margin-top: var(--space-4);
    border-radius: 2px;
    background: var(--gradiente-marca);
    transform-origin: left;
    animation: fill 1300ms ease-out both;
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(10px) scale(0.96);
    }
  }
  @keyframes fill {
    from {
      transform: scaleX(0);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    img,
    .bar {
      animation: none;
    }
  }
</style>
