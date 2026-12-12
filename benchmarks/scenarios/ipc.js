const samples = {single: [], sequential: [], concurrent: []};
const errors = [];
async function echo(group, message) {
    const start = performance.now();
    try {
        const reply = await studio.invoke('demo.echo', {message});
        if (reply.message !== message) throw Error('wrong echo');
        samples[group].push(performance.now() - start);
    } catch (error) { errors.push(error.code || error.message); }
}
await echo('single', '单次');
for (let i = 0; i < 32; i++) await echo('sequential', `顺序-${i}`);
for (let batch = 0; batch < 4; batch++) {
    await Promise.all(Array.from({length: 8}, (_, i) => echo('concurrent', `${batch}:${i}`)));
}
const before = await studio.invoke('demo.getState');
const event = new Promise(resolve => {
    function changed(state) { studio.off('demo.counter.changed', changed); resolve(state); }
    studio.on('demo.counter.changed', changed);
});
const changed = await studio.invoke('demo.increment');
const delivered = await event;
return JSON.stringify({samples, errors, before:before.value, after:changed.value,
    event: delivered.value === changed.value && delivered.revision === changed.revision});
