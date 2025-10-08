<?xml version="1.0" encoding="UTF-8"?>
<WebServiceRequestEntity>
   <description></description>
   <name>Post Object</name>
   <tag></tag>
   <elementGuidId>09276af2-eb13-43ec-8dae-ae458fa39b12</elementGuidId>
   <selectorMethod>BASIC</selectorMethod>
   <useRalativeImagePath>false</useRalativeImagePath>
   <autoUpdateContent>false</autoUpdateContent>
   <connectionTimeout>-1</connectionTimeout>
   <followRedirects>false</followRedirects>
   <httpBody></httpBody>
   <httpBodyContent>{
  &quot;text&quot;: &quot;{\n   \&quot;name\&quot;: \&quot;${name}\&quot;,\n   \&quot;data\&quot;: {\n      \&quot;year\&quot;: \&quot;${year}\&quot;,\n      \&quot;price\&quot;: \&quot;${price}\&quot;,\n      \&quot;CPU model\&quot;: \&quot;${model}\&quot;,\n      \&quot;Hard disk size\&quot;: \&quot;${size}\&quot;\n   }\n}&quot;,
  &quot;contentType&quot;: &quot;text/plain&quot;,
  &quot;charset&quot;: &quot;UTF-8&quot;
}</httpBodyContent>
   <httpBodyType>text</httpBodyType>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Content-Type</name>
      <type>Main</type>
      <value>application/json</value>
      <webElementGuid>c3b95652-4f65-4b6d-a62c-00af3276bd48</webElementGuid>
   </httpHeaderProperties>
   <katalonVersion>8.6.10</katalonVersion>
   <maxResponseSize>-1</maxResponseSize>
   <migratedVersion>5.4.1</migratedVersion>
   <restRequestMethod>POST</restRequestMethod>
   <restUrl>https://api.restful-api.dev/objects</restUrl>
   <serviceType>RESTful</serviceType>
   <soapBody></soapBody>
   <soapHeader></soapHeader>
   <soapRequestMethod></soapRequestMethod>
   <soapServiceEndpoint></soapServiceEndpoint>
   <soapServiceFunction></soapServiceFunction>
   <socketTimeout>-1</socketTimeout>
   <useServiceInfoFromWsdl>true</useServiceInfoFromWsdl>
   <variables>
      <defaultValue>'apple'</defaultValue>
      <description></description>
      <id>d183d1f7-c1ca-4fc3-bd80-25c40efa296e</id>
      <masked>false</masked>
      <name>name</name>
   </variables>
   <variables>
      <defaultValue>'2023'</defaultValue>
      <description></description>
      <id>5b53763b-71f7-4a91-8591-ee727664349e</id>
      <masked>false</masked>
      <name>year</name>
   </variables>
   <variables>
      <defaultValue>'15000'</defaultValue>
      <description></description>
      <id>6a10d7d0-b1f4-44e5-bd1e-e0344d5cedcf</id>
      <masked>false</masked>
      <name>price</name>
   </variables>
   <variables>
      <defaultValue>'m2'</defaultValue>
      <description></description>
      <id>a28646bd-99a3-4759-b46d-7f8260473452</id>
      <masked>false</masked>
      <name>model</name>
   </variables>
   <variables>
      <defaultValue>'512ssd'</defaultValue>
      <description></description>
      <id>4f4519ad-82ee-4265-898f-6ad6f86d1619</id>
      <masked>false</masked>
      <name>size</name>
   </variables>
   <verificationScript>import static org.assertj.core.api.Assertions.*

import com.kms.katalon.core.testobject.RequestObject
import com.kms.katalon.core.testobject.ResponseObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webservice.verification.WSResponseManager

import groovy.json.JsonSlurper
import internal.GlobalVariable as GlobalVariable

RequestObject request = WSResponseManager.getInstance().getCurrentRequest()

ResponseObject response = WSResponseManager.getInstance().getCurrentResponse()</verificationScript>
   <wsdlAddress></wsdlAddress>
</WebServiceRequestEntity>
