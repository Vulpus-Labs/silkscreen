// Keeps the audio thread's core awake (design/hosts.md, "Safari").
//
// Given a SharedArrayBuffer, it sleeps on Atomics.wait and wakes every
// 5 ms, doing nothing else, until terminated. Safari's AudioWorklet
// crackles when the machine is otherwise idle: between renders of a
// fraction of a millisecond its core falls into a deep idle and the next
// quantum misses its deadline. A thread waking this often keeps it out,
// at no cost that can be measured.

onmessage = (e) => {
  const nap = new Int32Array(e.data);
  for (;;) Atomics.wait(nap, 0, 0, 5);
};
