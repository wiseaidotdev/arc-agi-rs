# arc-agi-rs Node.js Documentation 🟩

The **`arc-agi-rs`** npm package provides native, synchronous Node.js bindings for the Rust `arc-agi-rs` library via [napi-rs](https://napi.rs/). The extension embeds its own Tokio runtime, giving callers a clean blocking-style API without the overhead of Promises or callbacks for one-off agent calls.

Requires Node.js ≥ 22.

## 📦 Installation

Install from npm:

```sh
npm install arc-agi-rs
```

Or build locally from source:

```sh
npm install
npm run build
```

## 🚀 Quick Start

```javascript
// If installed via npm: const { ArcAgiClient } = require("arc-agi-rs");
// For local development:
const { ArcAgiClient } = require(".");

const client = new ArcAgiClient("your-api-key", null, true /* cookieStore */);

const envs = client.listEnvironments();
console.log(`${envs.length} environments available`);

const cardId = client.openScorecard(null, ["agent"]);
const frame = client.reset("ls20", cardId, null, 42);
console.log(`GUID: ${frame.guid}  State: ${frame.state}`);

const result = client.closeScorecard(cardId);
console.log(`Final score: ${result.score.toFixed(2)}`);
```

## 🎮 Game Flow

```javascript
// If installed via npm: const { ArcAgiClient } = require("arc-agi-rs");
// For local development:
const { ArcAgiClient } = require(".");

const client = new ArcAgiClient("your-api-key", null, true);

const cardId = client.openScorecard(null, ["agent"]);
const envs = client.listEnvironments();
const gameId = envs[0].gameId;

let frame = client.reset(gameId, cardId);
const guid = frame.guid;

while (frame.state === "NOT_FINISHED") {
  const actionId = frame.availableActions[0];
  frame = client.step(gameId, cardId, guid, actionId, { x: 0, y: 0 });
  console.log(
    `State: ${frame.state}  Levels: ${frame.levelsCompleted}/${frame.winLevels}`,
  );
}

const scorecard = client.closeScorecard(cardId);
console.log(`Final score: ${scorecard.score.toFixed(2)}`);
```

## 📖 API Reference

### `ArcAgiClient`

```typescript
new ArcAgiClient(
  apiKey?: string,
  baseUrl?: string,
  cookieStore?: boolean,
  proxy?: string,
)
```

Falls back to the `ARC_API_KEY` and `ARC_BASE_URL` environment variables when arguments are `null` or omitted.

**Methods:**

| Method                                                         | Returns                | Description                                |
| -------------------------------------------------------------- | ---------------------- | ------------------------------------------ |
| `getAnonymousKey()`                                            | `string`               | Retrieve a temporary anonymous API key     |
| `listEnvironments()`                                           | `EnvironmentInfo[]`    | List all available game environments       |
| `getEnvironment(gameId)`                                       | `EnvironmentInfo`      | Get metadata for a single environment      |
| `openScorecard(sourceUrl?, tags?, competitionMode?)`           | `string`               | Create a scorecard and return its `cardId` |
| `getScorecard(cardId)`                                         | `EnvironmentScorecard` | Retrieve an existing scorecard             |
| `closeScorecard(cardId)`                                       | `EnvironmentScorecard` | Finalise a scorecard and return scores     |
| `reset(gameId, scorecardId, guid?, seed?)`                     | `FrameData`            | Reset a game to its initial state          |
| `step(gameId, scorecardId, guid, actionId, data?, reasoning?)` | `FrameData`            | Send one action and receive the next frame |

All methods throw on network or HTTP failure.

### `EnvironmentInfo`

| Property     | Type               | Description               |
| ------------ | ------------------ | ------------------------- |
| `gameId`     | `string`           | Unique game identifier    |
| `title`      | `string \| null`   | Human-readable title      |
| `defaultFps` | `number \| null`   | Default frames-per-second |
| `tags`       | `string[] \| null` | Classification tags       |

### `FrameData`

| Property           | Type             | Description                                                 |
| ------------------ | ---------------- | ----------------------------------------------------------- |
| `gameId`           | `string`         | Game identifier                                             |
| `guid`             | `string \| null` | Unique run identifier from the server                       |
| `state`            | `string`         | `"NOT_PLAYED"`, `"NOT_FINISHED"`, `"WIN"`, or `"GAME_OVER"` |
| `levelsCompleted`  | `number`         | Levels completed so far                                     |
| `winLevels`        | `number`         | Total levels required to win                                |
| `availableActions` | `number[]`       | Action IDs the agent may send next                          |
| `fullReset`        | `boolean`        | Whether the response is a full game reset                   |

### `EnvironmentScorecard`

| Property                     | Type              | Description                         |
| ---------------------------- | ----------------- | ----------------------------------- |
| `cardId`                     | `string`          | Scorecard identifier                |
| `score`                      | `number`          | Aggregate score (0.0–115.0)         |
| `competitionMode`            | `boolean \| null` | Whether competition mode is enabled |
| `totalEnvironmentsCompleted` | `number \| null`  | Environments fully completed        |
| `totalEnvironments`          | `number \| null`  | Total environments on the scorecard |
| `totalLevelsCompleted`       | `number \| null`  | Total levels completed              |
| `totalLevels`                | `number \| null`  | Total levels on the scorecard       |
| `totalActions`               | `number \| null`  | Total actions taken                 |
