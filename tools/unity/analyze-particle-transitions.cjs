// Read-only analysis of ParticlePreviewProbe exports; no asset-specific fitting.
const fs = require('fs');
if (process.argv.length < 3) throw new Error('Usage: node analyze-particle-transitions.cjs <probe.json>');
const report = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const result = report.systems.map(system => {
    const tracks = new Map();
    for (const frame of system.replayFrames || []) {
        for (const particle of frame.particles) {
            if (!tracks.has(particle.seed)) tracks.set(particle.seed, []);
            tracks.get(particle.seed).push({ time: frame.time, ...particle });
        }
    }
    const motion = [...tracks].map(([seed, samples]) => {
        let positiveVelocityAfterHalfSecond = 0, risingCenterAfterHalfSecond = 0;
        let maximumCenterVelocityDifference = 0;
        for (let i = 1; i < samples.length; ++i) {
            const a = samples[i - 1], b = samples[i], dt = b.time - a.time;
            if (b.time >= .5 && a.time >= .5) {
                if (b.velocity.y > .01) ++positiveVelocityAfterHalfSecond;
                if (b.position.y - a.position.y > .01) ++risingCenterAfterHalfSecond;
            }
            if (dt > 0) maximumCenterVelocityDifference = Math.max(maximumCenterVelocityDifference,
                Math.abs((b.position.y - a.position.y) / dt - (a.velocity.y + b.velocity.y) / 2));
        }
        return { seed, samples: samples.length, positiveVelocityAfterHalfSecond,
            risingCenterAfterHalfSecond, maximumCenterVelocityDifference };
    });
    const noiseWeights = (system.noiseAmountRandom || []).filter(row =>
        row.constantSize >= 0 && row.randomSize >= 0 && Math.abs(row.constantSize - 1) > 1e-5)
        .map(row => ({ seed: row.particleSeed, systemSeed: row.systemSeed,
            weight: (row.randomSize - 1) / (row.constantSize - 1) }));
    return { path: system.path, replayFrames: (system.replayFrames || []).length,
        motion, noiseWeights, needsUpdatedExport: !system.replayFrames };
});
console.log(JSON.stringify({ unityVersion: report.unityVersion, systems: result }, null, 2));
