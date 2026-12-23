# Contributing

## Before you push

```sh
sh tools/gate.sh
```

The gate is formatting, the lint wall, the whole test suite and a release build. It is the same
thing CI runs, and nothing lands red.

## How the code is laid out

One crate per job, under `crates/`. A reader never knows about an emitter; both meet at the IR.
`docs/architecture.md` has the whole map.

## Rules that keep the output honest

- **One shared primitive, never a copy.** A behaviour that two crates need belongs to the crate
  below both of them.
- **Every diagnostic teaches.** A new rule adds a row to the registry, with a long form that
  names the allowed alternative, and a test that renders it.
- **Both themes, every width.** A change to an emitter is proven at every width class, in light
  and dark, on every platform it touches.
- **The subset is the contract.** Anything a reader accepts, all three emitters can write.
