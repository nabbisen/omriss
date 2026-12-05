// How a script of omriss answers: it sends its answer as **one message**, then **waits for
// omriss to say it has it**. A script that has ended can be collected, with its channel, a
// few milliseconds later, and Dioxus then drops the query with the answer still unread
// (0.7.9, desktop `query.rs`): the page did its part, and omriss would never know.
// `field.rs`'s `answer_of` is the other side. Every script that answers uses these two
// (RFC-090 §9.4).
const answer = (...message) => {
  dioxus.send(message);
  return dioxus.recv();
};
