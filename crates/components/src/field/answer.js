// How a script of the draft fields answers omriss: it sends, then **waits for omriss to
// say it has the answer**. A script that has ended can be collected, with its channel, a
// few milliseconds later, and Dioxus then drops the query with the answer still unread
// (0.7.9, desktop `query.rs`): the write was made, and omriss would never know.
const answer = (kind, held) => {
  dioxus.send([kind, held]);
  return dioxus.recv();
};
