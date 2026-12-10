#if UNITY_EDITOR
// Optional editor diagnostic. Not included in the viewer build.
// Copy into a Unity project's Editor directory only with user authorization.
using System;
using System.Collections.Generic;
using System.IO;
using System.Reflection;
using UnityEditor;
using UnityEditor.SceneManagement;
using UnityEngine;
using UnityEngine.SceneManagement;
using Unity.Collections;

namespace UnityYamlViewer.Diagnostics
{
    public static class ParticlePreviewProbe
    {
        [Serializable] public class Report
        {
            public string unityVersion;
            public string selectedObject;
            public float fixedDeltaTime;
            public float maximumParticleDeltaTime;
            public List<SystemSample> systems = new List<SystemSample>();
        }
        [Serializable] public class SystemSample
        {
            public string path;
            public uint seed, probeSeed;
            public bool originalAutoSeed;
            public float delayMin, delayMax, lifetimeMin, lifetimeMax, sizeMin, sizeMax;
            public List<CurveSample> sizeCurves = new List<CurveSample>();
            public List<TimeSample> frames = new List<TimeSample>();
            public List<TimeSample> replayFrames = new List<TimeSample>();
            public List<TimeSample> singleReplayFrames = new List<TimeSample>();
            public bool startSize3D;
            public List<NoiseAmountSample> noiseAmountRandom = new List<NoiseAmountSample>();
            public List<SizeRandomSample> sizeRandom = new List<SizeRandomSample>();
            public List<RandomWord> initialRandomState = new List<RandomWord>();
            public List<NoiseSizeSample> noiseSize = new List<NoiseSizeSample>();
            public List<NoiseMotionSample> noiseMotion = new List<NoiseMotionSample>();
            public List<ColorRandomSample> colorRandom = new List<ColorRandomSample>();
            public string meshAsset;
            public Vector3[] meshSourceVertices;
        }
        [Serializable] public class NoiseMotionSample
        {
            public float speed, time, bakedSize;
            public Vector3 position;
        }
        [Serializable] public class NoiseAmountSample
        {
            public uint systemSeed, particleSeed;
            public float constantSize, randomSize;
        }
        [Serializable] public class ColorRandomSample
        {
            public uint seed;
            public Color32 color;
        }
        [Serializable] public class NoiseSizeSample
        {
            public float frequency, bakedSize;
            public bool damping;
            public uint seed;
        }
        [Serializable] public class SizeRandomSample
        {
            public uint seed;
            public float normalizedAge, lower, upper, currentSize;
        }
        [Serializable] public class RandomWord
        {
            public string path;
            public uint value;
        }
        [Serializable] public class CurveSample
        {
            public float normalizedAge, lower, upper;
        }
        [Serializable] public class TimeSample
        {
            public float time;
            public float stepSeconds;
            public bool fixedTimeStep;
            public float actualStartDelay;
            public int count;
            public List<ParticleSample> particles = new List<ParticleSample>();
            public Vector3[] bakedMeshVertices;
            public Vector2[] bakedUV;
        }
        [Serializable] public class ParticleSample
        {
            public uint seed;
            public float lifetime, remainingLifetime, age, normalizedAge;
            public Vector3 position, velocity;
            public Vector3 rotation3D, currentSize3D;
            public float startSize, currentSize;
            public Vector2 bakedSize;
            public Color32 startColor, currentColor;
        }

        [MenuItem("Tools/Unity YAML Viewer/Export selected particle probe")]
        public static void ExportSelected()
        {
            var selected = Selection.activeGameObject;
            if (!selected) { Debug.LogWarning("Select a particle effect first."); return; }
            var sources = selected.GetComponentsInChildren<ParticleSystem>(true);
            if (sources.Length == 0) { Debug.LogWarning("No particle systems in selection."); return; }
            // A native file dialog chooses the output; cancel leaves no file.
            var output = EditorUtility.SaveFilePanel("Export particle probe", "",
                selected.name + "-particle-probe.json", "json");
            if (String.IsNullOrEmpty(output)) return;
            var report = new Report { unityVersion = Application.unityVersion,
                selectedObject = selected.name, fixedDeltaTime = Time.fixedDeltaTime,
                maximumParticleDeltaTime = Time.maximumParticleDeltaTime };
            foreach (var source in sources)
                report.systems.Add(SampleSystem(source, selected.transform));
            File.WriteAllText(output, JsonUtility.ToJson(report, true),
                new System.Text.UTF8Encoding(false));
            Debug.Log("Particle probe written: " + output);
        }

        static SystemSample SampleSystem(ParticleSystem source, Transform root)
        {
            var main = source.main;
            var data = new SystemSample { path = PathOf(source.transform, root),
                seed = source.randomSeed, originalAutoSeed = source.useAutoRandomSeed,
                delayMin = main.startDelay.constantMin, delayMax = main.startDelay.constantMax,
                lifetimeMin = main.startLifetime.constantMin, lifetimeMax = main.startLifetime.constantMax,
                sizeMin = main.startSize.constantMin, sizeMax = main.startSize.constantMax };
            data.startSize3D = main.startSize3D;
            var size = source.sizeOverLifetime;
            if (size.enabled)
                foreach (var t in new[] { 0f, .1f, .25f, .5f, .75f, .85f, .9f, .95f, 1f })
                    data.sizeCurves.Add(new CurveSample { normalizedAge = t,
                        lower = size.size.Evaluate(t, 0f), upper = size.size.Evaluate(t, 1f) });

            // Never simulate, play, stop, modify or clone scripts on the source.
            // Only copy the native particle component onto a hidden probe object.
            var scene = EditorSceneManager.NewPreviewScene();
            var holder = new GameObject("UnityYamlViewer_ReadOnlyParticleProbe");
            holder.hideFlags = HideFlags.HideAndDontSave;
            SceneManager.MoveGameObjectToScene(holder, scene);
            Mesh baked = null;
            try
            {
                var probe = holder.AddComponent<ParticleSystem>();
                probe.Stop(false, ParticleSystemStopBehavior.StopEmittingAndClear);
                EditorUtility.CopySerialized(source, probe);
                probe.Stop(false, ParticleSystemStopBehavior.StopEmittingAndClear);
                var sub = probe.subEmitters; sub.enabled = false;
                var collision = probe.collision; collision.enabled = false;
                var trigger = probe.trigger; trigger.enabled = false;
                var external = probe.externalForces; external.enabled = false;
                var lights = probe.lights; lights.enabled = false;
                var probeMain = probe.main; probeMain.playOnAwake = false;
                probe.useAutoRandomSeed = false;
                // A source with automatic seeding is sampled using its current seed.
                // This does not promise matching a different source restart.
                data.probeSeed = data.seed == 0 ? 1u : data.seed;
                probe.randomSeed = data.probeSeed;
                var renderer = holder.GetComponent<ParticleSystemRenderer>();
                var sourceRenderer = source.GetComponent<ParticleSystemRenderer>();
                var meshProbe = sourceRenderer && sourceRenderer.renderMode == ParticleSystemRenderMode.Mesh;
                if (meshProbe && renderer)
                {
                    EditorUtility.CopySerialized(sourceRenderer, renderer);
                    renderer.enableGPUInstancing = false;
                    probeMain.maxParticles = 1;
                    var sourceMesh = sourceRenderer.mesh;
                    if (sourceMesh && sourceMesh.vertexCount <= 4096)
                    {
                        data.meshAsset = AssetDatabase.GetAssetPath(sourceMesh);
                        using (var meshes = MeshUtility.AcquireReadOnlyMeshData(sourceMesh))
                        using (var positions = new NativeArray<Vector3>(sourceMesh.vertexCount, Allocator.Temp))
                        {
                            meshes[0].GetVertices(positions);
                            data.meshSourceVertices = positions.ToArray();
                        }
                    }
                }
                if (renderer) renderer.enabled = false;
                // Bake the final billboard, including appearance changes that
                // GetCurrentSize alone does not expose. Keep particle order.
                if (renderer) renderer.sortMode = ParticleSystemSortMode.None;
                var cameraObject = new GameObject("ProbeCamera");
                cameraObject.hideFlags = HideFlags.HideAndDontSave;
                cameraObject.transform.SetParent(holder.transform, false);
                cameraObject.transform.localPosition = new Vector3(0f, 0f, -10000f);
                var camera = cameraObject.AddComponent<Camera>();
                camera.enabled = false; camera.orthographic = true;
                camera.orthographicSize = 1000f; camera.aspect = 1f;
                camera.nearClipPlane = .01f; camera.farClipPlane = 20000f;
                baked = new Mesh { hideFlags = HideFlags.HideAndDontSave };
                var particles = new ParticleSystem.Particle[Math.Min(main.maxParticles, 4096)];
                var delayField = typeof(ParticleSystem.PlaybackState).GetField("m_StartDelay",
                    BindingFlags.Instance | BindingFlags.NonPublic | BindingFlags.Public);
                foreach (var fixedStep in new[] { true, false })
                    foreach (var time in new[] { .001f, .01f, .02f, .05f, .1f, .13f, .14f, .2f, .25f, .35f, .4f, .49f, .6f })
                    {
                        // Simulate can leave the system paused with live particles.
                        // Unity rejects randomSeed changes until it is fully stopped.
                        probe.Stop(false, ParticleSystemStopBehavior.StopEmittingAndClear);
                        probe.randomSeed = data.probeSeed;
                        probe.Simulate(time, false, true, fixedStep);
                        var frame = new TimeSample { time = time, fixedTimeStep = fixedStep,
                            actualStartDelay = delayField == null ? -1f :
                                Convert.ToSingle(delayField.GetValue(probe.GetPlaybackState())) };
                        frame.count = probe.GetParticles(particles);
                        baked.Clear();
                        if (renderer) renderer.BakeMesh(baked, camera, false);
                        var vertices = baked.vertices;
                        if (frame.count == 1 && vertices.Length <= 4096)
                        {
                            frame.bakedMeshVertices = vertices;
                            frame.bakedUV = baked.uv;
                        }
                        if (!fixedStep && time == .001f)
                            ReadRandomWords(probe.GetPlaybackState(), "playback", data.initialRandomState, 0);
                        for (var i = 0; i < Math.Min(frame.count, 256); ++i)
                        {
                            var p = particles[i];
                            var age = p.startLifetime - p.remainingLifetime;
                            frame.particles.Add(new ParticleSample { seed = p.randomSeed,
                                lifetime = p.startLifetime, remainingLifetime = p.remainingLifetime,
                                age = age, normalizedAge = p.startLifetime > 0 ? age / p.startLifetime : 0,
                                position = p.position, velocity = p.velocity,
                                rotation3D = p.rotation3D, currentSize3D = p.GetCurrentSize3D(probe),
                                startSize = p.startSize, currentSize = p.GetCurrentSize(probe),
                                bakedSize = vertices.Length == frame.count * 4 ?
                                    QuadSize(vertices, i * 4) : new Vector2(-1f, -1f),
                                startColor = p.startColor, currentColor = p.GetCurrentColor(probe) });
                        }
                        data.frames.Add(frame);
                    }
                // A continuous 120-Hz replay distinguishes actual playback from
                // restarting Simulate(t), whose native substeps depend on t.
                // Keep this bounded and avoid changing the original system.
                if (!meshProbe && (source.noise.enabled || source.limitVelocityOverLifetime.enabled))
                {
                    probe.Stop(false, ParticleSystemStopBehavior.StopEmittingAndClear);
                    probe.randomSeed = data.probeSeed;
                    for (var step = 1; step <= 120; ++step)
                    {
                        probe.Simulate(1f / 120f, false, step == 1, false);
                        var frame = new TimeSample { time = step / 120f, fixedTimeStep = false };
                        frame.count = probe.GetParticles(particles);
                        baked.Clear(); if (renderer) renderer.BakeMesh(baked, camera, false);
                        var vertices = baked.vertices;
                        for (var i = 0; i < Math.Min(frame.count, 256); ++i)
                        {
                            var p = particles[i]; var age = p.startLifetime - p.remainingLifetime;
                            frame.particles.Add(new ParticleSample { seed = p.randomSeed,
                                lifetime = p.startLifetime, remainingLifetime = p.remainingLifetime,
                                age = age, normalizedAge = p.startLifetime > 0 ? age / p.startLifetime : 0,
                                position = p.position, velocity = p.velocity,
                                rotation3D = p.rotation3D, currentSize3D = p.GetCurrentSize3D(probe),
                                startSize = p.startSize, currentSize = p.GetCurrentSize(probe),
                                bakedSize = vertices.Length == frame.count * 4 ?
                                    QuadSize(vertices, i * 4) : new Vector2(-1f, -1f),
                                startColor = p.startColor, currentColor = p.GetCurrentColor(probe) });
                        }
                        data.replayFrames.Add(frame);
                    }
                    // Retain the original modules but render one particle, so
                    // quad order cannot be confused with GetParticles order.
                    // Two replay cadences also expose timestep aliasing.
                    probeMain.maxParticles = 1;
                    foreach (var rate in new[] { 60, 120 })
                    {
                        probe.Stop(false, ParticleSystemStopBehavior.StopEmittingAndClear);
                        probe.randomSeed = data.probeSeed;
                        for (var step = 1; step <= rate; ++step)
                        {
                            probe.Simulate(1f / rate, false, step == 1, false);
                            var frame = new TimeSample { time = step / (float)rate, stepSeconds = 1f / rate };
                            frame.count = probe.GetParticles(particles);
                            baked.Clear(); if (renderer) renderer.BakeMesh(baked, camera, false);
                            var vertices = baked.vertices;
                            if (frame.count == 1 && vertices.Length == 4)
                            {
                                var p = particles[0]; var age = p.startLifetime - p.remainingLifetime;
                                frame.bakedMeshVertices = vertices; frame.bakedUV = baked.uv;
                                frame.particles.Add(new ParticleSample { seed = p.randomSeed,
                                    lifetime = p.startLifetime, remainingLifetime = p.remainingLifetime,
                                    age = age, normalizedAge = p.startLifetime > 0 ? age / p.startLifetime : 0,
                                    position = p.position, velocity = p.velocity, rotation3D = p.rotation3D,
                                    currentSize3D = p.GetCurrentSize3D(probe), startSize = p.startSize,
                                    currentSize = p.GetCurrentSize(probe), bakedSize = QuadSize(vertices, 0),
                                    startColor = p.startColor, currentColor = p.GetCurrentColor(probe) });
                            }
                            data.singleReplayFrames.Add(frame);
                        }
                    }
                }
                if (source.noise.enabled)
                {
                    // Hold position, age and size constant to isolate whether
                    // frequency damping also scales appearance noise.
                    probe.Stop(false, ParticleSystemStopBehavior.StopEmittingAndClear);
                    var isolatedMain = probe.main;
                    isolatedMain.startDelay = 0f; isolatedMain.startLifetime = 1f;
                    isolatedMain.startSize = 1f; isolatedMain.startSpeed = 0f;
                    isolatedMain.gravityModifier = 0f; isolatedMain.maxParticles = 1;
                    var shape = probe.shape; shape.enabled = false;
                    var force = probe.forceOverLifetime; force.enabled = false;
                    var velocity = probe.velocityOverLifetime; velocity.enabled = false;
                    var limit = probe.limitVelocityOverLifetime; limit.enabled = false;
                    var lifetimeSize = probe.sizeOverLifetime; lifetimeSize.enabled = false;
                    var emission = probe.emission;
                    emission.enabled = true; emission.rateOverTime = 0f;
                    emission.SetBursts(new[] { new ParticleSystem.Burst(0f, 1) });
                    var noise = probe.noise;
                    noise.enabled = true; noise.positionAmount = 0f;
                    noise.rotationAmount = 0f; noise.sizeAmount = 1f;
                    noise.strength = 1f; noise.separateAxes = false;
                    noise.scrollSpeed = 0f; noise.remapEnabled = false;
                    noise.octaveCount = 1;
                    foreach (var frequency in new[] { .25f, .5f, 1f, 2f })
                        foreach (var damping in new[] { false, true })
                        {
                            probe.Stop(false, ParticleSystemStopBehavior.StopEmittingAndClear);
                            noise.frequency = frequency; noise.damping = damping;
                            probe.randomSeed = data.probeSeed;
                            probe.Simulate(.02f, false, true, false);
                            var count = probe.GetParticles(particles);
                            baked.Clear(); if (renderer) renderer.BakeMesh(baked, camera, false);
                            var vertices = baked.vertices;
                            data.noiseSize.Add(new NoiseSizeSample { frequency = frequency,
                                damping = damping, seed = count > 0 ? particles[0].randomSeed : 0,
                                bakedSize = vertices.Length == 4 ? QuadSize(vertices, 0).x : -1f });
                        }
                    noise.frequency = .5f; noise.damping = true;
                    foreach (var speed in new[] { 0f, 100f, 600f })
                        foreach (var time in new[] { .001f, .01f, .02f, .03f, .04f, .05f, .06f, .08f, .1f, .12f, .15f, .2f, .25f, .3f, .4f, .5f })
                        {
                            probe.Stop(false, ParticleSystemStopBehavior.StopEmittingAndClear);
                            isolatedMain.startSpeed = speed; probe.randomSeed = data.probeSeed;
                            probe.Simulate(time, false, true, false);
                            var count = probe.GetParticles(particles);
                            baked.Clear(); if (renderer) renderer.BakeMesh(baked, camera, false);
                            var vertices = baked.vertices;
                            data.noiseMotion.Add(new NoiseMotionSample { speed = speed, time = time,
                                position = count > 0 ? particles[0].position : Vector3.zero,
                                bakedSize = vertices.Length == 4 ? QuadSize(vertices, 0).x : -1f });
                        }
                    // Isolate the Noise Size Amount random stream. Both runs
                    // use the same emitted particle and stationary noise field;
                    // (randomSize-1)/(constantSize-1) recovers its random weight.
                    isolatedMain.startSpeed = 0f;
                    for (uint systemSeed = 1; systemSeed <= 256; ++systemSeed)
                    {
                        var sample = new NoiseAmountSample { systemSeed = systemSeed };
                        for (var mode = 0; mode < 2; ++mode)
                        {
                            probe.Stop(false, ParticleSystemStopBehavior.StopEmittingAndClear);
                            probe.randomSeed = systemSeed;
                            noise.sizeAmount = mode == 0 ? new ParticleSystem.MinMaxCurve(1f) :
                                new ParticleSystem.MinMaxCurve(0f, 1f);
                            probe.Simulate(.02f, false, true, false);
                            var count = probe.GetParticles(particles);
                            if (count != 1) throw new InvalidOperationException("Noise amount probe requires one particle");
                            if (mode == 0) sample.particleSeed = particles[0].randomSeed;
                            else if (sample.particleSeed != particles[0].randomSeed)
                                throw new InvalidOperationException("Noise amount probe changed the particle seed");
                            baked.Clear(); if (renderer) renderer.BakeMesh(baked, camera, false);
                            var vertices = baked.vertices;
                            var value = vertices.Length == 4 ? QuadSize(vertices, 0).x : -1f;
                            if (mode == 0) sample.constantSize = value; else sample.randomSize = value;
                        }
                        data.noiseAmountRandom.Add(sample);
                    }
                }
                // Query native lifetime-size randomness with controlled particle
                // fields. No simulation or changes to the source are involved.
                if (size.enabled && !size.separateAxes)
                {
                    // Restore the source settings after the isolated noise test.
                    probe.Stop(false, ParticleSystemStopBehavior.StopEmittingAndClear);
                    EditorUtility.CopySerialized(source, probe);
                    probe.Stop(false, ParticleSystemStopBehavior.StopEmittingAndClear);
                    var seeds = new HashSet<uint>();
                    for (uint s = 0; s < 256; ++s) seeds.Add(s);
                    foreach (var frame in data.frames)
                        foreach (var p in frame.particles) seeds.Add(p.seed);
                    foreach (var s in seeds)
                        foreach (var age in new[] { .25f, .5f, .75f })
                        {
                            var p = new ParticleSystem.Particle { randomSeed = s,
                                startSize = 1f, startLifetime = 1f,
                                remainingLifetime = 1f - age };
                            data.sizeRandom.Add(new SizeRandomSample { seed = s,
                                normalizedAge = age, lower = size.size.Evaluate(age, 0f),
                                upper = size.size.Evaluate(age, 1f),
                                currentSize = p.GetCurrentSize(probe) });
                        }
                    var colors = probe.colorOverLifetime;
                    colors.enabled = true;
                    var black = new Gradient(); var white = new Gradient();
                    black.SetKeys(new[] { new GradientColorKey(Color.black, 0f), new GradientColorKey(Color.black, 1f) },
                        new[] { new GradientAlphaKey(0f, 0f), new GradientAlphaKey(0f, 1f) });
                    white.SetKeys(new[] { new GradientColorKey(Color.white, 0f), new GradientColorKey(Color.white, 1f) },
                        new[] { new GradientAlphaKey(1f, 0f), new GradientAlphaKey(1f, 1f) });
                    colors.color = new ParticleSystem.MinMaxGradient(black, white);
                    foreach (var s in seeds)
                    {
                        var p = new ParticleSystem.Particle { randomSeed = s,
                            startColor = new Color32(255, 255, 255, 255),
                            startLifetime = 1f, remainingLifetime = .5f };
                        data.colorRandom.Add(new ColorRandomSample { seed = s, color = p.GetCurrentColor(probe) });
                    }
                }
            }
            finally
            {
                if (baked) UnityEngine.Object.DestroyImmediate(baked);
                UnityEngine.Object.DestroyImmediate(holder);
                EditorSceneManager.ClosePreviewScene(scene);
            }
            return data;
        }

        static void ReadRandomWords(object state, string path, List<RandomWord> result, int depth)
        {
            if (state == null || depth > 5) return;
            if (state is uint)
            {
                result.Add(new RandomWord { path = path, value = (uint)state });
                return;
            }
            var type = state.GetType();
            if (type.IsPrimitive || type.IsEnum) return;
            foreach (var field in type.GetFields(BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic))
                ReadRandomWords(field.GetValue(state), path + "." + field.Name, result, depth + 1);
        }
        static Vector2 QuadSize(Vector3[] vertices, int start)
        {
            // Quad corner ordering may differ between Unity versions. The
            // longest distance from any corner is the diagonal, not an edge.
            var distances = new[] {
                Vector3.Distance(vertices[start], vertices[start + 1]),
                Vector3.Distance(vertices[start], vertices[start + 2]),
                Vector3.Distance(vertices[start], vertices[start + 3]) };
            Array.Sort(distances);
            return new Vector2(distances[0], distances[1]);
        }

        static string PathOf(Transform t, Transform root)
        {
            var result = t.name;
            while (t != root && t.parent) { t = t.parent; result = t.name + "/" + result; }
            return result;
        }
    }
}
#endif
