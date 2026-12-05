import { writable } from 'svelte/store';
import { user as userMod } from 'core-lib';
import { avatar as avatarApi, saveAvatar } from '../api/users.js';

const SIZE = 256;

/// the avatar of the current user as a data url
export const avatar = writable<string | null>(null);

// the user the avatar belongs to
let loadedFor: string | null = null;
// increased on every change, so a slow load does not overwrite a save
let version = 0;

/// only loads once per user
export async function loadAvatar(sess: userMod.Session | null) {
	if (!sess || !sess.isValid() || loadedFor === sess.userId) return;
	loadedFor = sess.userId;
	avatar.set(null);

	const v = ++version;
	try {
		const data = await avatarApi(sess.token);
		if (v === version) avatar.set(data);
	} catch (e) {
		if (v === version) loadedFor = null;
		console.log('could not load avatar', e);
	}
}

/// crops the image to a square, scales it down and saves it
export async function uploadAvatar(file: File, token: string) {
	await setAvatar(await imageToAvatar(file), token);
}

export async function removeAvatar(token: string) {
	await setAvatar(null, token);
}

async function setAvatar(data: string | null, token: string) {
	version++;
	await saveAvatar(data, token);
	avatar.set(data);
}

/// crops the image to a square and scales it down to a jpeg data url
async function imageToAvatar(file: File): Promise<string> {
	const img = await createImageBitmap(file);
	const side = Math.min(img.width, img.height);

	const canvas = document.createElement('canvas');
	canvas.width = SIZE;
	canvas.height = SIZE;
	const ctx = canvas.getContext('2d')!;
	// jpeg has no transparency, which would turn black
	ctx.fillStyle = '#fff';
	ctx.fillRect(0, 0, SIZE, SIZE);
	ctx.drawImage(
		img,
		(img.width - side) / 2,
		(img.height - side) / 2,
		side,
		side,
		0,
		0,
		SIZE,
		SIZE,
	);
	img.close();

	return canvas.toDataURL('image/jpeg', 0.85);
}
