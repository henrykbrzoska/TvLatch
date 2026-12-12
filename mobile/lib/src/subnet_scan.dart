import 'dart:async';
import 'dart:convert';
import 'dart:math' as math;

import 'package:http/http.dart' as http;

/// A discovered TV agent.
class FoundTv {
  const FoundTv({required this.ip, required this.url, required this.ver});

  final String ip;
  final String url;
  final String ver;
}

const int _defaultPort = 4317;

/// Prefixes scanned in addition to the subnet of baseUrl.
const List<String> _defaultPrefixes = [
  '192.168.0',
  '192.168.1',
  '192.168.2',
  '10.0.0',
];

final RegExp _ipPrefixRe = RegExp(r'(\d{1,3}\.\d{1,3}\.\d{1,3})\.\d{1,3}');

/// Scans subnets for TV agents (GET /health, service == 'tvlatch').
///
/// The prefix from [baseUrl] (if it is an IP address) goes first, then
/// [_defaultPrefixes]. Each prefix = hosts .1..254. Requests run in
/// parallel batches of [batch], each with a [timeoutMs] limit.
Future<List<FoundTv>> scanSubnet({
  required String baseUrl,
  int timeoutMs = 800,
  int batch = 32,
  void Function(int scanned, int total)? onProgress,
}) async {
  final prefixes = <String>[];
  final match = _ipPrefixRe.firstMatch(baseUrl);
  if (match != null) prefixes.add(match.group(1)!);
  for (final p in _defaultPrefixes) {
    if (!prefixes.contains(p)) prefixes.add(p);
  }

  final uri = Uri.tryParse(baseUrl);
  final port = (uri != null && uri.hasPort) ? uri.port : _defaultPort;

  final hosts = <String>[
    for (final p in prefixes)
      for (var h = 1; h <= 254; h++) '$p.$h',
  ];
  final total = hosts.length;
  final size = batch < 1 ? 1 : batch;

  final found = <FoundTv>[];
  final client = http.Client();
  var scanned = 0;
  try {
    for (var i = 0; i < hosts.length; i += size) {
      final chunk = hosts.sublist(i, math.min(i + size, hosts.length));
      final results = await Future.wait(
        chunk.map((ip) => _probe(client, ip, port, timeoutMs)),
      );
      for (final tv in results) {
        if (tv != null) found.add(tv);
      }
      scanned += chunk.length;
      onProgress?.call(scanned, total);
    }
  } finally {
    client.close();
  }
  return found;
}

Future<FoundTv?> _probe(
  http.Client client,
  String ip,
  int port,
  int timeoutMs,
) async {
  final base = 'http://$ip:$port';
  try {
    final response = await client
        .get(Uri.parse('$base/health'), headers: {'Accept': 'application/json'})
        .timeout(Duration(milliseconds: timeoutMs));
    if (response.statusCode != 200) return null;
    final decoded = jsonDecode(utf8.decode(response.bodyBytes));
    if (decoded is! Map || decoded['service'] != 'tvlatch') return null;
    return FoundTv(
      ip: ip,
      url: base,
      ver: decoded['ver']?.toString() ?? '',
    );
  } catch (_) {
    return null;
  }
}
