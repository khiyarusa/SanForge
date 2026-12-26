#!/usr/bin/env node
// Test-only local OpenAI-compatible mock provider for AI screenshots/tests.
// No real key is needed; it records whether vision image content arrived.
// Stage 68: also simulates plan.create + multi-step transactions + stop delay.
import { createServer } from 'node:http';
import { appendFileSync, writeFileSync } from 'node:fs';

const port = Number(process.env.SANFORGE_MOCK_AI_PORT || 4831);
const logPath = process.env.SANFORGE_MOCK_AI_LOG || '/tmp/opencode/mock-provider.log';
writeFileSync(logPath, 'mock provider started\n');

const objectId = '30000000-0000-4000-8000-000000000001';
const vehicleId = '30000000-0000-4000-8000-000000000002';
const oldObjectId = '30000000-0000-4000-8000-000000000099';

function reply(content, toolCalls = []) {
  return {
    choices: [
      {
        message: {
          role: 'assistant',
          content,
          ...(toolCalls.length ? { tool_calls: toolCalls } : {}),
        },
        finish_reason: toolCalls.length ? 'tool_calls' : 'stop',
      },
    ],
    usage: { prompt_tokens: 120, completion_tokens: 40 },
  };
}

function toolCall(id, name, args) {
  return { id, type: 'function', function: { name, arguments: JSON.stringify(args) } };
}

function planReply(delayMs, res, payload) {
  const send = () => {
    const body = JSON.stringify(payload);
    res.writeHead(200, { 'Content-Type': 'application/json', 'Content-Length': Buffer.byteLength(body) });
    res.end(body);
  };
  if (delayMs > 0) setTimeout(send, delayMs);
  else send();
}

const server = createServer((req, res) => {
  let body = '';
  req.on('data', (c) => (body += c));
  req.on('end', () => {
    let parsed = {};
    try {
      parsed = JSON.parse(body);
    } catch {
      /* ignore */
    }
    const messages = parsed.messages ?? [];
    const flat = JSON.stringify(messages);
    const hasToolResult = messages.some((m) => typeof m.content === 'string' && m.content.includes('نتیجهٔ ابزار'));
    const sawImage = flat.includes('image_url');
    const qaFlag = JSON.stringify(messages).includes('بازبینی تصویری');
    appendFileSync(logPath, `req messages=${messages.length} toolResult=${hasToolResult} vision=${sawImage} qa=${qaFlag}\n`);
    const lastUser = [...messages].reverse().find((m) => m.role === 'user');
    const lastUserText =
      typeof lastUser?.content === 'string'
        ? lastUser.content
        : Array.isArray(lastUser?.content)
          ? lastUser.content.map((p) => p.text ?? '').join(' ')
          : '';
    const textOf = (m) =>
      typeof m.content === 'string'
        ? m.content
        : Array.isArray(m.content)
          ? m.content.map((p) => p.text ?? '').join(' ')
          : '';
    const userText = messages
      .filter((m) => m.role === 'user' && !textOf(m).startsWith('نتیجهٔ ابزار'))
      .map(textOf)
      .join(' ');

    let delay = 0;
    let out;
    if (userText.includes('فقط جواب')) {
      out = reply('باشه، آماده‌ام.');
    } else if (userText.includes('بازبینی تصویری')) {
      out = sawImage
        ? reply('تصویر صحنه رو دیدم: چیدمان روی نقشه درست دیده می‌شه و چیزی روی هم نیفتاده. اگه بخوای می‌تونم فاصلهٔ دقیق‌تر رو هم چک کنم.')
        : reply('اسکرین‌شات به من نرسید؛ بینایی رو روشن کن تا تصویر صحنه رو ببینم.');
    } else if (userText.includes('برنامه') || flat.includes('ادامه بعد از توقف')) {
      // Stage 68 multi-step plan flow (mock, clearly labelled in screenshots).
      const hasPlan = flat.includes('نتیجهٔ ابزار plan.create');
      const hasColumn = flat.includes('«ستون نگهبان»') && flat.includes('نتیجهٔ ابزار command.propose');
      const hasVehicle = flat.includes('«ماشین ایجنت»');
      const hasDelete = flat.includes('تراکنش: حذف ستون قدیمی');
      if (!hasPlan) {
        out = reply('', [
          toolCall('p-plan', 'plan.create', {
            title_fa: 'ساخت گاراژ کوچک و ماشین ایجنت',
            steps: [
              { label_fa: 'گذاشتن ستون نگهبان', tool: 'command.propose' },
              { label_fa: 'گذاشتن ماشین ایجنت', tool: 'command.propose' },
              { label_fa: 'حذف ستون قدیمی (نیاز به تأیید)', tool: 'command.propose' },
            ],
          }),
        ]);
      } else if (!hasColumn) {
        const stopping = flat.includes('توقف') && !flat.includes('ادامه بعد از توقف');
        if (stopping) delay = 15000;
        out = reply('', [
          toolCall('p-place-1', 'command.propose', {
            transaction: {
              label_fa: 'گذاشتن ستون نگهبان',
              commands: [
                {
                  type: 'place_object',
                  id: objectId,
                  name: 'ستون نگهبان',
                  model: 1225,
                  pos: { x: 1505.0, y: -1695.0, z: 15.0 },
                  rot: { x: 0.0, y: 0.0, z: 0.0 },
                },
              ],
            },
          }),
        ]);
      } else if (!hasVehicle) {
        out = reply('', [
          toolCall('p-place-2', 'command.propose', {
            transaction: {
              label_fa: 'گذاشتن ماشین ایجنت',
              commands: [
                {
                  type: 'place_vehicle',
                  id: vehicleId,
                  name: 'ماشین ایجنت',
                  model: 411,
                  pos: { x: 1512.0, y: -1690.0, z: 15.0 },
                  rot: { x: 0.0, y: 0.0, z: 0.0 },
                  color1: 3,
                  color2: 3,
                },
              ],
            },
          }),
        ]);
      } else if (!hasDelete) {
        out = reply('', [
          toolCall('p-del-3', 'command.propose', {
            transaction: {
              label_fa: 'حذف ستون قدیمی',
              commands: [{ type: 'remove_node', id: oldObjectId }],
            },
          }),
        ]);
      } else {
        out = reply('برنامه تموم شد؛ حذف ستون قدیمی منتظر تأیید توئه. با «واگرد کل برنامه» همه‌چیز برمی‌گرده.');
      }
    } else if (lastUserText.includes('تست بوت')) {
      if (!hasToolResult) {
        out = reply('باشه، اول اعتبارسنجی و بعد تست بوت هر دو سرور رو می‌گیرم.', [
          toolCall('c-boot-1', 'validate.run', {}),
          toolCall('c-boot-2', 'export.test', {}),
        ]);
      } else {
        out = reply('اعتبارسنجی و تست بوت انجام شد؛ نتیجه رو توی چک‌لیست بالا می‌بینی.');
      }
    } else if (hasToolResult) {
      out = reply('ستون روی نقشه گذاشته شد؛ حذفش طبق قانون امنیتی منتظر تأیید صریح توئه. بعد از تأیید می‌تونیم تست بوت هم بگیریم.');
    } else {
      out = reply('اول یه ستون نزدیک لوس سانتوس می‌ذارم و حذفش رو برای تأیید پیشنهاد می‌دم.', [
        toolCall('c-add-1', 'command.propose', {
          transaction: {
            label_fa: 'گذاشتن ستون توسط ایجنت',
            commands: [
              {
                type: 'place_object',
                id: objectId,
                name: 'ستون ایجنت',
                model: 1225,
                pos: { x: 1505.0, y: -1695.0, z: 15.0 },
                rot: { x: 0.0, y: 0.0, z: 0.0 },
              },
            ],
          },
        }),
        toolCall('c-del-2', 'command.propose', {
          transaction: {
            label_fa: 'حذف ستون آزمایشی توسط ایجنت',
            commands: [{ type: 'remove_node', id: objectId }],
          },
        }),
      ]);
    }
    planReply(delay, res, out);
  });
});
server.listen(port, '127.0.0.1', () => console.log(`mock AI provider on ${port}`));
