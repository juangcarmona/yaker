#:property PublishAot=false

using System.Net;
using System.Net.Http.Headers;
using System.Net.Http.Json;
using System.Text.Json;
using System.Text.Json.Nodes;

if (args is not [("candidate" or "baseline") and var server, var address] ||
    !Uri.TryCreate(address, UriKind.Absolute, out var endpoint) ||
    !endpoint.IsLoopback || endpoint.Scheme != "http")
{
    throw new ArgumentException("Expected candidate or baseline, and a loopback HTTP address.");
}

var options = new JsonSerializerOptions(JsonSerializerDefaults.Web);
var contract = JsonSerializer.Deserialize<Contract>(Console.In.ReadToEnd(), options)
    ?? throw new InvalidDataException("Missing contract fixture.");
if (contract.FixtureVersion != 1)
    throw new InvalidDataException("Unknown contract fixture version.");

using var http = new HttpClient(new SocketsHttpHandler { AllowAutoRedirect = false, UseProxy = false })
{
    BaseAddress = endpoint,
    Timeout = TimeSpan.FromSeconds(10),
};
http.DefaultRequestHeaders.Authorization = new AuthenticationHeaderValue("Bearer",
    Environment.GetEnvironmentVariable("YAKER_FIXTURE_TOKEN")
    ?? throw new InvalidOperationException("Set YAKER_FIXTURE_TOKEN to the synthetic reader token."));
http.DefaultRequestHeaders.Add("x-request-id", contract.RequestId);

var cases = contract.Cases.Where(example => example.Server == server).ToArray();
if (cases.Length == 0)
    throw new InvalidDataException($"No contract cases for {server}.");

foreach (var example in cases)
{
    var requestBody = example.Request.Body;
    using var request = new HttpRequestMessage(HttpMethod.Parse(example.Request.Method), example.Request.Path);
    if (example.Request.RepeatSourceRevision is int copies)
    {
        var expanded = JsonNode.Parse(requestBody.GetRawText())!.AsObject();
        var pair = expanded["sourceRevisions"]!.AsArray().Single()!;
        expanded["sourceRevisions"] = new JsonArray(Enumerable.Range(0, copies)
            .Select(_ => pair.DeepClone()).ToArray());
        requestBody = JsonSerializer.SerializeToElement(expanded, options);
    }

    if (example.Request.PadBodyToBytes is int size)
    {
        byte[] bytes = JsonSerializer.SerializeToUtf8Bytes(requestBody, options);
        if (bytes.Length > size)
            throw new InvalidDataException($"{example.Id} cannot fit the requested padding size.");
        var padded = new byte[size];
        Array.Fill(padded, (byte)' ');
        bytes.CopyTo(padded, 0);
        request.Content = new ByteArrayContent(padded);
        request.Content.Headers.ContentType = new MediaTypeHeaderValue("application/json");
    }
    else if (example.Id.StartsWith("allowed-", StringComparison.Ordinal) ||
             example.Id.StartsWith("empty-", StringComparison.Ordinal))
    {
        // Use the web defaults and JsonContent used by the DomusMind adapter.
        var typed = requestBody.Deserialize<RestrictedSearchRequest>(options)
            ?? throw new InvalidDataException($"{example.Id} request body is missing.");
        if (!JsonElement.DeepEquals(requestBody, JsonSerializer.SerializeToElement(typed, options)))
            throw new InvalidDataException($"{example.Id} typed request differs from the fixture.");
        request.Content = JsonContent.Create(typed, options: options);
    }
    else
    {
        request.Content = JsonContent.Create(requestBody, options: options);
    }

    using var response = await http.SendAsync(request);
    if ((int)response.StatusCode != example.Expected.Status ||
        response.Headers.GetValues("x-request-id").Single() != contract.RequestId)
        throw new InvalidDataException($"{example.Id} failed with status {(int)response.StatusCode}.");

    JsonElement body = await response.Content.ReadFromJsonAsync<JsonElement>(options);
    if (!JsonElement.DeepEquals(body, example.Expected.Body))
        throw new InvalidDataException($"{example.Id} response differs from the fixture.");

    if (response.IsSuccessStatusCode)
    {
        var typed = body.Deserialize<SearchResponse>(options);
        if (typed?.Results is null ||
            !JsonElement.DeepEquals(body, JsonSerializer.SerializeToElement(typed, options)))
            throw new InvalidDataException($"{example.Id} could not decode the DomusMind passage shape.");
    }
    else
    {
        var typed = body.Deserialize<ErrorResponse>(options);
        if (typed?.Error is null || typed.Error.RequestId != contract.RequestId ||
            !JsonElement.DeepEquals(body, JsonSerializer.SerializeToElement(typed, options)))
            throw new InvalidDataException($"{example.Id} could not decode the error envelope.");
    }
}
Console.WriteLine($".NET verified {cases.Length} {server} HTTP contract cases.");

if (server == "candidate")
{
    var path = cases.Single(example => example.Id == "allowed-text").Request.Path;
    var id = "8390b126-1ee3-49db-b179-68714c6db2f2";
    var guidPair = new SourceRevision($"document-{id}", $"publication-{id}");
    var asciiPair = new SourceRevision(new string('a', 512), new string('b', 128));
    var unicodePair = new SourceRevision(new string('ñ', 256), new string('é', 64));
    foreach (var (name, pair) in new[] { ("opaque UUID", guidPair), ("max ASCII", asciiPair), ("max Unicode", unicodePair) })
    {
        var sample = new RestrictedSearchRequest("¿Qué hay de primero?", "text", 5,
            Enumerable.Repeat(pair, 256).ToArray());
        int bytes = JsonSerializer.SerializeToUtf8Bytes(sample, options).Length;
        var onePair = sample with { SourceRevisions = [pair] };
        var twoPairs = sample with { SourceRevisions = [pair, pair] };
        int onePairBytes = JsonSerializer.SerializeToUtf8Bytes(onePair, options).Length;
        int extraPairBytes = JsonSerializer.SerializeToUtf8Bytes(twoPairs, options).Length - onePairBytes;
        int pairsWithinBudget = Math.Min(256, 1 + (65536 - onePairBytes) / extraPairBytes);
        var fitting = sample with { SourceRevisions = Enumerable.Repeat(pair, pairsWithinBudget).ToArray() };
        using var accepted = await http.PostAsJsonAsync(path, fitting, options);
        if (accepted.StatusCode != HttpStatusCode.OK)
            throw new InvalidDataException($"{name} scope failed at {pairsWithinBudget} pairs.");
        if (pairsWithinBudget < 256)
        {
            var oneMore = sample with { SourceRevisions = Enumerable.Repeat(pair, pairsWithinBudget + 1).ToArray() };
            using var oversized = await http.PostAsJsonAsync(path, oneMore, options);
            if (oversized.StatusCode != HttpStatusCode.RequestEntityTooLarge)
                throw new InvalidDataException($"{name} scope did not return 413 over the byte limit.");
        }
        Console.WriteLine($"{name} scope has {bytes} bytes for 256 pairs. Yaker accepts {pairsWithinBudget} within both caps.");
    }
}

record Contract(int FixtureVersion, string RequestId, ContractCase[] Cases);
record ContractCase(string Id, string Server, Request Request, Response Expected);
record Request(string Method, string Path, JsonElement Body, int? RepeatSourceRevision, int? PadBodyToBytes);
record Response(int Status, JsonElement Body);
record SourceRevision(string SourceKey, string Revision);
record RestrictedSearchRequest(string Query, string Mode, int Limit, SourceRevision[] SourceRevisions);
record SearchResponse(YakerPassage[] Results);
record YakerPassage(string Text, string SourceKey, string Revision, string? Reference, int StartLine, int EndLine);
record ErrorResponse(YakerError Error);
record YakerError(string Code, string Message, bool Retryable, string RequestId);
