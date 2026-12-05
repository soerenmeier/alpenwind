<script lang="ts">
	import { onDestroy } from 'svelte';
	import { apps } from '../lib/apps';
	import { getCore } from 'core-lib';
	import DateTime from 'chuchi-legacy/time/DateTime';
	import { avatar, loadAvatar } from '../lib/avatar';

	const cl = getCore();
	const { user, session } = cl;

	loadAvatar(session.get());

	let dayStr = '';
	let dateStr = '';
	let timeStr = '';
	function updateTimeStr() {
		const now = new DateTime();
		dayStr = now.toStrDay();
		dateStr = `${now.date}. ${now.toStrMonth()} ${now.year}`;
		timeStr = now.toStrShortTime();
	}

	updateTimeStr();
	const timeInterval = setInterval(updateTimeStr, 5000);

	onDestroy(() => {
		clearInterval(timeInterval);
	});
</script>

<div id="apps" class="abs-full bg-image">
	<div class="welcome">
		<div class="greeting">
			{#if $avatar}
				<a href="/settings" class="avatar">
					<img src={$avatar} alt="" />
				</a>
			{/if}
			<h1>Hallo {$user.name}!</h1>
		</div>
		<p class="date-style date-cont">
			<span class="day">{dayStr}</span>
			<span class="date">{dateStr}</span>
			<span class="time">{timeStr}</span>
		</p>
	</div>

	<div class="apps">
		{#each apps as app}
			<a href={app.uri()} class="app">
				<span class="icon" style="--icon: url('{app.icon()}')"></span>
				<h4>{app.name()}</h4>
			</a>
		{/each}
	</div>
</div>

<style>
	#apps {
		padding: 120px;
	}

	.welcome {
		display: flex;
		margin-bottom: 70px;
		padding: 25px;
		border: 1px solid var(--blur-border-color);
		backdrop-filter: blur(20px) brightness(0.6);
		border-radius: 10px;
		justify-content: space-between;
		align-items: center;
	}

	.greeting {
		display: flex;
		align-items: center;
		gap: 15px;
	}

	.avatar {
		display: block;
		width: 50px;
		height: 50px;
		flex-shrink: 0;
	}

	.avatar img {
		display: block;
		width: 100%;
		height: 100%;
		border-radius: 50%;
		object-fit: cover;
	}

	h1 {
		font-size: 25px;
	}

	.date-style {
		font-size: 20px;
		font-weight: 500;
		color: rgba(255, 255, 255, 0.69);
	}

	.day::after,
	.date::after {
		content: ',';
	}

	.apps {
		display: grid;
		grid-template-columns: repeat(6, 1fr);
		grid-gap: calc((100% - 600px) / 5);
	}

	.app {
		display: block;
		text-decoration: none;
		overflow: hidden;
	}

	.icon {
		display: block;
		padding-top: 100%;
		border-radius: 25%;
		background-color: #fff;
		background-image: var(--icon);
		background-size: 70%;
		background-repeat: no-repeat;
		background-position: center;
	}

	h4 {
		margin-top: 8px;
		text-align: center;
	}

	@media (max-width: 1300px) {
		#apps {
			padding: 60px;
		}

		.apps {
			grid-template-columns: repeat(5, 1fr);
			grid-gap: calc((100% - 450px) / 4);
		}
	}

	@media (max-width: 900px) {
		#apps {
			padding: 30px;
		}

		.welcome {
			margin-bottom: 40px;
		}

		.avatar {
			width: 40px;
			height: 40px;
		}

		h1 {
			font-size: 20px;
		}

		.date-style {
			font-size: 18px;
		}
	}

	@media (max-width: 500px) {
		#apps {
			padding: 20px;
		}

		.day {
			display: none;
		}

		.date {
			display: none;
		}

		.apps {
			grid-template-columns: repeat(4, 1fr);
			grid-gap: calc((100% - 300px) / 3);
		}

		h4 {
			font-size: 13px;
		}
	}
</style>
