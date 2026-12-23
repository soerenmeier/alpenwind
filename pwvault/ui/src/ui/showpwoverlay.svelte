<script>
	import { onMount, onDestroy, createEventDispatcher } from 'svelte';
	import { fade } from 'svelte/transition';

	/* consts */
	const dispatch = createEventDispatcher();

	/* Vars */
	export let site;
	export let username;
	// the decrypted password
	export let password;

	let copyBtn;
	let copyText = 'Kopiere';
	let copyTimeout;

	/// Event handlers
	let ovCont;
	// not on click, which also fires on the overlay when a text selection
	// started in the box ends outside of it
	function onOverlayMouseDown(e) {
		if (e.target !== ovCont) return;

		dispatch('close');
	}

	async function onCopyClick() {
		try {
			await navigator.clipboard.writeText(password);
			copyText = 'Kopiert';
		} catch (e) {
			console.log('error', e);
			copyText = 'Fähler';
		}

		clearTimeout(copyTimeout);
		copyTimeout = setTimeout(() => (copyText = 'Kopiere'), 2000);
	}

	onMount(() => {
		copyBtn.focus();
	});

	onDestroy(() => clearTimeout(copyTimeout));
</script>

<div
	class="showpw-overlay abs-full"
	transition:fade={{ duration: 200 }}
	bind:this={ovCont}
	on:mousedown={onOverlayMouseDown}
>
	<div class="box" role="dialog" aria-modal="true" aria-label={site}>
		<div class="texts">
			<h2>{site}</h2>
			<p class="user">{username}</p>
		</div>

		<div class="fields">
			<span class="password" translate="no">{password}</span>
			<button type="button" bind:this={copyBtn} on:click={onCopyClick}>
				{copyText}
			</button>
		</div>
	</div>
</div>

<style>
	.showpw-overlay {
		position: fixed;
		display: flex;
		padding: 20px;
		background-color: rgba(0, 0, 0, 0.6);
		z-index: 40;
		align-items: center;
		justify-content: center;
	}

	.box {
		min-width: 300px;
		max-width: min(500px, 100%);
		background-color: var(--gray);
		border: 1px solid var(--dark-border-color);
		border-radius: 8px;
	}

	.texts {
		padding: 14px 18px;
		overflow-wrap: anywhere;
	}

	.user {
		color: var(--real-light-gray);
	}

	.fields {
		display: flex;
		border-top: 1px solid var(--dark-border-color);
	}

	.password {
		flex: 1;
		max-height: 50vh;
		padding: 8px 18px;
		font-family: monospace;
		line-height: 23px;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
		overflow-y: auto;
		user-select: all;
	}

	button {
		width: 90px;
		flex-shrink: 0;
		background-color: #3c7bd5;
		border: none;
		padding: 8px 0;
		color: var(--white);
		cursor: pointer;
		transition: background-color 0.2s ease;
		border-bottom-right-radius: 6px;
	}

	button:hover {
		background-color: #2465c1;
	}
</style>
