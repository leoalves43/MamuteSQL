import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';
import { disableNativeMenu } from './lib/nativeMenu';

disableNativeMenu(document);

mount(App, { target: document.getElementById('app')! });
