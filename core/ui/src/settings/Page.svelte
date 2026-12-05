<script>
	import { save as saveUser, logout } from '../api/users';
	import {
		avatar,
		loadAvatar,
		uploadAvatar,
		removeAvatar,
	} from '../lib/avatar';
	import BackBtn from 'core-lib-ui/BackBtn';
	import FormBtn from 'core-lib-ui/FormBtn';
	import FormInput from 'core-lib-ui/FormInput';
	import { getCore } from 'core-lib';

	const cl = getCore();
	const { user, session } = cl;

	loadAvatar(session.get());

	let suser = null;
	let passwordRepeat = '';
	function updateSuser(user) {
		suser = user;
		suser.password = '';
		passwordRepeat = '';
	}
	$: updateSuser($user);

	let loading = false;
	let error = '';
	async function onSaveUser(e) {
		e.preventDefault();

		if (suser.password !== passwordRepeat) {
			error = 'Passwörter stimme ned überi';
			return;
		}

		error = '';
		loading = true;
		try {
			$user = await saveUser(
				suser.name,
				suser.password,
				session.getValid().token,
			);
		} catch (e) {
			console.log('save error', e);
			error = 'Benutzer het ned chöne gspichered werde';
		}

		loading = false;
	}

	let fileInput;
	let avatarLoading = false;
	let avatarError = '';
	function onAvatarPick() {
		if (!avatarLoading) fileInput.click();
	}

	async function onAvatarChange() {
		const file = fileInput.files[0];
		fileInput.value = '';
		if (!file) return;

		await updateAvatar(token => uploadAvatar(file, token));
	}

	async function onAvatarRemove() {
		await updateAvatar(removeAvatar);
	}

	async function updateAvatar(fn) {
		if (avatarLoading) return;
		avatarError = '';
		avatarLoading = true;
		try {
			await fn(session.getValid().token);
		} catch (e) {
			console.log('avatar error', e);
			avatarError = 'Bild het ned chöne gspichered werde';
		}

		avatarLoading = false;
	}

	async function onLogout(e) {
		e.preventDefault();
		e.stopPropagation();

		try {
			await logout(session.getValid().token);
		} catch (e) {
			console.log('could not logout', e);
		}

		window.location.href = '/';
	}
</script>

<div id="settings">
	<header>
		<BackBtn href="/" />
	</header>

	<main>
		<section class="update-avatar">
			<h2>Profilbild</h2>
			<div class="avatar-row">
				<span class="avatar">
					{#if $avatar}
						<img src={$avatar} alt="" />
					{:else}
						<span class="initial">{$user.name.slice(0, 1)}</span>
					{/if}
				</span>

				<div class="avatar-btns">
					<FormBtn
						text="Bild uslade"
						loading={avatarLoading}
						on:click={onAvatarPick}
					/>
					<input
						type="file"
						accept="image/*"
						bind:this={fileInput}
						on:change={onAvatarChange}
					/>
					{#if $avatar}
						<button
							class="avatar-remove"
							on:click={onAvatarRemove}
							disabled={avatarLoading}
						>
							Entferne
						</button>
					{/if}
				</div>
			</div>

			{#if avatarError}
				<p class="error">{avatarError}</p>
			{/if}
		</section>

		<section class="update-user">
			<h2>Benutzer bearbeite</h2>
			<form on:submit={onSaveUser}>
				<FormInput
					name="name"
					label="Name"
					placeholder="Name igäh"
					bind:value={suser.name}
					required
				/>
				<FormInput
					type="password"
					name="password"
					label="Passwort"
					placeholder="Passwort igäh"
					bind:value={suser.password}
				/>
				<FormInput
					type="password"
					name="password-repeat"
					label="Passwort Wiederhole"
					placeholder="Passwort igäh"
					bind:value={passwordRepeat}
				/>

				{#if error}
					<p class="error">{error}</p>
				{/if}

				<div class="btns">
					<FormBtn text="Spichere" {loading} />
					<button class="logout" on:click={onLogout}>Abmelde</button>
				</div>
			</form>
		</section>
	</main>
</div>

<style>
	header {
		margin-top: 20px;
	}

	main {
		max-width: 400px;
		margin: 0 auto;
		margin-top: 30px;
	}

	section {
		margin-top: 20px;
		padding: 20px;
		background-color: var(--gray);
		border: 1px solid var(--dark-border-color);
		border-radius: 8px;
	}

	h2 {
		margin-bottom: 30px;
	}

	form :global(input) {
		margin-bottom: 20px;
	}

	.btns {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	.avatar-row {
		display: flex;
		align-items: center;
		gap: 20px;
	}

	.avatar {
		display: flex;
		width: 80px;
		height: 80px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: 50%;
		overflow: hidden;
		background-color: var(--dark-border-color);
	}

	.avatar img {
		width: 100%;
		height: 100%;
		object-fit: cover;
	}

	.initial {
		font-size: 32px;
		text-transform: uppercase;
	}

	.avatar-btns {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 10px;
	}

	.avatar-btns input {
		display: none;
	}

	.update-avatar .error {
		margin-top: 15px;
		margin-bottom: 0;
	}

	.avatar-remove,
	.logout {
		background-color: transparent;
		border: none;
		color: #707070;
		transition: color 0.2s ease;
		cursor: pointer;
	}

	.logout:hover {
		color: #808080;
	}

	.error {
		margin-bottom: 15px;
	}
</style>
